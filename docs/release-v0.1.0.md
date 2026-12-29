# v0.1.0 · ESP32-C5 / C6 随机数采样台

使用 ESP32-C5 或 C6 通过原生 USB 采样，在 Windows 或 macOS 浏览器中生成随机数。默认每组生成 20 个标准正态分布随机数，也可切换连续均匀分布。通过“＋ 添加参数组”设置多组分布和数量，一次生成后按组查看直方图、导出 CSV 或保存原始字节。

CSV 预览支持显示单个参数组或全部组，可以一键复制当前显示范围内的所有数据行。

| 附件 | 用途 |
| --- | --- |
| `ESP32-C6-Sampler-0.1.0-Windows-x64.zip` | Windows x64 桌面程序，解压后双击其中的 exe |
| `ESP32-C6-Sampler-0.1.0-macOS.zip` | macOS 桌面启动器，需要 Chrome 或 Edge |
| `ESP32-TRNG-0.1.0-Firmware.zip` | C5 和 C6 的独立固件及烧录说明 |
| `SHA256SUMS.txt` | 三个 ZIP 的 SHA-256 校验值 |

两个平台的桌面程序都兼容两种采样固件。Windows 与 C6 的实机采样已有验证记录。C5 固件已编译通过，C5 实机采样和 macOS 实机 USB 通信待验证。macOS 包未经 Apple 签名或公证。
