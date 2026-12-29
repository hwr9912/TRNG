#![no_std]
#![no_main]

use esp_hal::{
    Blocking, main,
    rng::{Trng, TrngSource},
    usb::usb_serial_jtag::{Config, TxError, UsbSerialJtag},
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

esp_bootloader_esp_idf::esp_app_desc!();

fn send(usb: &mut UsbSerialJtag<'_, Blocking>, mut data: &[u8]) -> Result<(), TxError> {
    while !data.is_empty() {
        let written = usb.write(data)?;
        data = &data[written..];
    }
    Ok(())
}

fn sample(usb: &mut UsbSerialJtag<'_, Blocking>, rng: &Trng) -> Result<(), TxError> {
    send(usb, b"C6TRNG1\n")?;
    let mut block = [0; 256];
    for _ in 0..256 {
        rng.read(&mut block);
        send(usb, &block)?;
    }
    send(usb, b"ENDTRNG\n")?;
    usb.flush()
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());
    let _source = TrngSource::new(p.RNG, p.ADC1);
    let rng = Trng::try_new().unwrap();
    #[cfg(feature = "esp32c6")]
    let (dp, dm) = (p.GPIO13, p.GPIO12);
    #[cfg(feature = "esp32c5")]
    let (dp, dm) = (p.GPIO14, p.GPIO13);
    let mut usb = UsbSerialJtag::new(p.USB_DEVICE, dp, dm, Config::default()).unwrap();
    let mut command = [0];
    loop {
        if matches!(usb.read(&mut command), Ok(1)) && command[0] == b'R' {
            // A closed host may time out midway. The next request starts a fresh frame.
            let _ = sample(&mut usb, &rng);
        }
    }
}
