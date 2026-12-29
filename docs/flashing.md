# 烧录发布版固件

解压固件 ZIP，按开发板模组上的型号选择 `esp32c5.elf` 或 `esp32c6.elf`。安装 `espflash`（本版使用 4.7.0 验证）后，在解压目录打开终端。若已安装 Rust，可运行 `cargo +stable install espflash --locked` 安装烧录工具。

1. 用数据线连接开发板的原生 USB 接口，关闭正在使用该串口的监视器或采样任务。
2. 运行 `espflash list-ports` 找到设备。下方的 `COM8` 是 Windows 端口示例，macOS 可替换为实际的 `/dev/cu.*` 路径。
3. 烧录将覆盖板上现有应用。根据芯片型号执行对应的一条命令。

| 芯片 | 在解压目录执行 |
| --- | --- |
| ESP32-C5 | `espflash flash --chip esp32c5 --port COM8 esp32c5.elf` |
| ESP32-C6 | `espflash flash --chip esp32c6 --port COM8 esp32c6.elf` |

烧录完成后打开桌面采样台，刷新或选择设备，点击“生成随机数”。默认应显示 20 个生成值，导出的 CSV 为一行，以英文逗号分隔这 20 个数值。
