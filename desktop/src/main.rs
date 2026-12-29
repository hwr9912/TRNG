use serialport::{ClearBuffer, SerialPortType};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process::Command,
    time::Duration,
};

fn devices() -> io::Result<Vec<String>> {
    Ok(serialport::available_ports()?
        .into_iter()
        .filter_map(|p| match p.port_type {
            SerialPortType::UsbPort(info) if (info.vid, info.pid) == (0x303a, 0x1001) => {
                Some(p.port_name)
            }
            _ => None,
        })
        .collect())
}

fn open_port(name: &str) -> io::Result<Box<dyn serialport::SerialPort>> {
    if !devices()?.iter().any(|port| port == name) {
        return Err(io::Error::other("设备已断开，请重新连接。"));
    }
    let port = serialport::new(name, 115200)
        .timeout(Duration::from_secs(3))
        .open()?;
    port.clear(ClearBuffer::Input)?;
    Ok(port)
}

fn read_frame(port: &mut dyn serialport::SerialPort) -> io::Result<Vec<u8>> {
    port.write_all(b"R")?;
    let mut marker = [0; 8];
    port.read_exact(&mut marker)?;
    if &marker != b"C6TRNG1\n" {
        return Err(io::Error::other("未识别到采样固件，请检查所选设备。"));
    }
    let mut bytes = vec![0; 65536];
    port.read_exact(&mut bytes)?;
    port.read_exact(&mut marker)?;
    if &marker != b"ENDTRNG\n" {
        return Err(io::Error::other("数据帧不完整，请重试。"));
    }
    Ok(bytes)
}

fn generate(path: &str) -> io::Result<Vec<u8>> {
    let fields: Vec<_> = path.split('/').collect();
    let (port, mode, first, second, count) = match fields.as_slice() {
        [port, mode, a, b] => (*port, *mode, *a, *b, 16384),
        [port, mode, a, b, n] => (
            *port,
            *mode,
            *a,
            *b,
            n.parse::<usize>()
                .ok()
                .filter(|n| (1..=1_000_000).contains(n))
                .ok_or_else(|| io::Error::other("生成数量须为 1 至 1,000,000 的整数。"))?,
        ),
        _ => return Err(io::Error::other("生成参数不完整。")),
    };
    let number = |s: &str| {
        s.parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or_else(|| io::Error::other("请输入有限数值。"))
    };
    let (a, b) = (number(first)?, number(second)?);
    match mode {
        "uniform" if a < b && (b - a).is_finite() => (),
        "normal" if b > 0.0 && (a.abs() + 7.0 * b).is_finite() => (),
        _ => {
            return Err(io::Error::other(
                "请检查参数：上限须大于下限，标准差须为正，数值须在浮点范围内。",
            ));
        }
    }
    let raw_len = if mode == "normal" {
        count.div_ceil(2) * 8
    } else {
        count * 4
    };
    let mut port = open_port(port)?;
    let mut raw = Vec::with_capacity(raw_len);
    while raw.len() < raw_len {
        let block = read_frame(port.as_mut())?;
        raw.extend_from_slice(&block[..(raw_len - raw.len()).min(block.len())]);
    }
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes.try_into().unwrap());
    // Frame starts with the original hardware bytes, followed by little-endian f64 values.
    let mut frame = Vec::with_capacity(raw_len + count * 8);
    frame.extend_from_slice(&raw);
    if mode == "normal" {
        for pair in raw.chunks_exact(8) {
            for value in esp32c6_sampler::normal_pair(word(&pair[..4]), word(&pair[4..]), a, b) {
                frame.extend_from_slice(&value.to_le_bytes());
            }
        }
        frame.truncate(raw_len + count * 8);
    } else {
        for bytes in raw.chunks_exact(4) {
            let value = esp32c6_sampler::uniform(word(bytes), a, b);
            frame.extend_from_slice(&value.to_le_bytes());
        }
    }
    Ok(frame)
}

fn serve(mut stream: TcpStream, address: &str) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut input = BufReader::new((&stream).take(8192));
    let mut request = String::new();
    input.read_line(&mut request)?;
    let mut host_ok = false;
    let mut sample_requested = false;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        }
        if line == "\r\n" {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            if key.eq_ignore_ascii_case("host") {
                host_ok = value.trim() == address;
            }
            if key.eq_ignore_ascii_case("x-c6-sample") {
                sample_requested = value.trim() == "1";
            }
        }
    }
    if !host_ok {
        return Ok(());
    }
    let mut fields = request.split_whitespace();
    let method = fields.next();
    let path = fields.next().unwrap_or("");
    let result = match (method, path) {
        (Some("GET"), "/") => Ok((
            "text/html; charset=utf-8",
            include_bytes!("index.html").to_vec(),
        )),
        (Some("GET"), "/favicon.ico") => Ok((
            "image/x-icon",
            include_bytes!("../assets/esp32c6.ico").to_vec(),
        )),
        (Some("GET"), "/ports") => {
            devices().map(|p| ("text/plain; charset=utf-8", p.join("\n").into_bytes()))
        }
        (Some("POST"), p) if sample_requested && p.starts_with("/generate/") => {
            generate(&p[10..]).map(|bytes| ("application/octet-stream", bytes))
        }
        (Some("POST"), p) if sample_requested && p.starts_with("/sample/") => open_port(&p[8..])
            .and_then(|mut port| read_frame(port.as_mut()))
            .map(|bytes| ("application/octet-stream", bytes)),
        _ => Err(io::Error::other("无法处理此请求。")),
    };
    let (status, mime, body) = match result {
        Ok((mime, body)) => ("200 OK", mime, body),
        Err(err) => (
            "400 Bad Request",
            "text/plain; charset=utf-8",
            err.to_string().into_bytes(),
        ),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?.to_string();
    let url = format!("http://{address}/");
    println!("采样界面 {url}\n关闭本窗口即可退出。");
    #[cfg(windows)]
    let _ = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(&url).spawn();
    for connection in listener.incoming() {
        if let Ok(stream) = connection {
            let _ = serve(stream, &address);
        }
    }
    Ok(())
}
