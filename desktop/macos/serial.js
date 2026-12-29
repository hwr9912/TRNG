// Embedded with the Rust WebAssembly module so the packaged page works offline.
const serialFilter = {usbVendorId: 0x303a, usbProductId: 0x1001};
const mathModule = WebAssembly.instantiate(Uint8Array.from(atob('__MATH_WASM__'), c => c.charCodeAt(0)));
let selectedPort;

async function readHardware(port, destination) {
  await port.open({baudRate: 115200, bufferSize: 65536});
  const reader = port.readable.getReader();
  const writer = port.writable.getWriter();
  try {
    const header = new TextEncoder().encode('C6TRNG1\n');
    const trailer = new TextEncoder().encode('ENDTRNG\n');
    const block = new Uint8Array(65536 + trailer.length);
    for (let offset = 0; offset < destination.length; offset += 65536) {
      let expired = false;
      const timer = setTimeout(() => {expired = true; reader.cancel().catch(()=>{});}, 8000);
      try {
        await writer.write(Uint8Array.of(82));
        let matched = 0, used = 0;
        while (used < block.length) {
          const {value, done} = await reader.read();
          if (expired || done) throw new Error('USB 采样中断或超时，请重新选择设备。');
          let cursor = 0;
          while (cursor < value.length && matched < header.length) {
            const byte = value[cursor++];
            matched = byte === header[matched] ? matched + 1 : Number(byte === header[0]);
          }
          const data = value.subarray(cursor);
          if (data.length > block.length - used) throw new Error('USB 数据帧长度错误。');
          block.set(data, used);
          used += data.length;
        }
        if (!trailer.every((v,i)=>block[65536+i]===v)) throw new Error('USB 数据帧校验失败。');
        destination.set(block.subarray(0, Math.min(65536, destination.length-offset)), offset);
      } finally {clearTimeout(timer);}
    }
  } finally {
    reader.releaseLock();
    writer.releaseLock();
    await port.close();
  }
}

window.macSerial = {
  async choose() {
    if (!navigator.serial) throw new Error('请使用支持串口的 Chrome 或 Edge 打开此应用。');
    selectedPort = await navigator.serial.requestPort({filters:[serialFilter]});
  },
  async request(path) {
    if (path === '/ports') return new Response(selectedPort ? 'ESP32-C6' : '');
    if (!selectedPort) throw new Error('请先选择设备。');
    const [,action,port,mode,first,second,quantity] = path.split('/');
    const a=Number(first), b=Number(second), n=Number(quantity);
    const normal=mode==='normal';
    if (action!=='generate' || port!=='ESP32-C6' || !Number.isInteger(n) || n<1 || n>1000000 ||
        !Number.isFinite(a) || !Number.isFinite(b) ||
        !(normal ? b>0 && Number.isFinite(Math.abs(a)+7*b) :
          mode==='uniform' && a<b && Number.isFinite(b-a))) throw new Error('生成参数超出范围。');
    const rawLength = normal ? Math.ceil(n/2)*8 : n*4;
    const frame = new ArrayBuffer(rawLength+n*8);
    const {instance} = await mathModule;
    await readHardware(selectedPort, new Uint8Array(frame,0,rawLength));
    const view = new DataView(frame);
    for(let i=0;i<n;i++) {
      let value;
      if(normal) {
        const pair=Math.floor(i/2)*8;
        value=instance.exports.normal(view.getUint32(pair,true),view.getUint32(pair+4,true),a,b,i%2);
      } else {
        value=instance.exports.uniform(view.getUint32(i*4,true),a,b);
      }
      view.setFloat64(rawLength+i*8,value,true);
    }
    return new Response(frame);
  }
};
