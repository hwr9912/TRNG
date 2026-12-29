"""Package desktop applications and prebuilt ESP32-C5/C6 firmware for release."""
import base64
import hashlib
import plistlib
import tomllib
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "release"
VERSION = tomllib.loads((HERE / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
NAME = "ESP32-C6-Sampler"


def encode(data):
    return base64.b64encode(data).decode("ascii")


def member(archive, name, data, mode=0o644):
    info = ZipInfo(name)
    info.create_system = 3
    info.external_attr = (0o100000 | mode) << 16
    archive.writestr(info, data, compress_type=ZIP_DEFLATED)


def main():
    OUT.mkdir(exist_ok=True)
    exe = HERE / "target/x86_64-pc-windows-msvc/release/esp32c6-sampler.exe"
    windows = OUT / f"{NAME}-{VERSION}-Windows-x64.zip"
    with ZipFile(windows, "w") as archive:
        member(archive, NAME + ".exe", exe.read_bytes(), 0o755)

    wasm = HERE / "target/wasm32-unknown-unknown/release/esp32c6_sampler.wasm"
    serial = (HERE / "macos/serial.js").read_text(encoding="utf-8")
    serial = serial.replace("__MATH_WASM__", encode(wasm.read_bytes()))
    page = (HERE / "src/index.html").read_text(encoding="utf-8-sig")
    page = page.replace("<title>", '<link rel="icon" href="favicon.ico"><title>', 1)
    page = page.replace("<script>", "<script>" + serial + "</script>\n<script>", 1)
    info = {
        "CFBundleExecutable": "launch", "CFBundleIdentifier": "local.esp32c6.sampler",
        "CFBundleName": NAME, "CFBundleDisplayName": "ESP32-C6 随机数采样台",
        "CFBundleIconFile": "Sampler.icns", "CFBundlePackageType": "APPL",
        "CFBundleVersion": "1", "CFBundleShortVersionString": VERSION,
        "CFBundleInfoDictionaryVersion": "6.0",
    }
    mac = OUT / f"{NAME}-{VERSION}-macOS.zip"
    prefix = NAME + ".app/Contents/"
    with ZipFile(mac, "w") as archive:
        member(archive, prefix + "Info.plist", plistlib.dumps(info))
        launcher = (HERE / "macos/launch").read_text(encoding="utf-8").encode()
        member(archive, prefix + "MacOS/launch", launcher, 0o755)
        member(archive, prefix + "Resources/index.html", page.encode())
        member(archive, prefix + "Resources/Sampler.icns", (HERE / "assets/esp32c6.icns").read_bytes())
        member(archive, prefix + "Resources/favicon.ico", (HERE / "assets/esp32c6.ico").read_bytes())
    firmware = OUT / f"ESP32-TRNG-{VERSION}-Firmware.zip"
    target = HERE.parent / "target"
    elf = Path("riscv32imac-unknown-none-elf/release/TRNG")
    with ZipFile(firmware, "w") as archive:
        member(archive, "esp32c5.elf", (target / "esp32c5" / elf).read_bytes())
        member(archive, "esp32c6.elf", (target / elf).read_bytes())
        member(archive, "README.md", (HERE.parent / "docs/flashing.md").read_bytes())
    checksums = []
    for path in (windows, mac, firmware):
        with ZipFile(path) as archive:
            assert archive.testzip() is None
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        checksums.append(f"{digest}  {path.name}")
        print(path.name, digest)
    (OUT / "SHA256SUMS.txt").write_bytes(("\n".join(checksums) + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
