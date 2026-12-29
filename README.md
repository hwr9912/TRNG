# ESP32-C5 / C6 随机数采样台

用 ESP32-C5 或 C6 的硬件随机数生成器采样，通过原生 USB 在电脑上生成均匀分布或正态分布的随机数。两种固件使用相同的采样协议，可共用桌面程序。界面支持指定生成数量、查看频数直方图、导出生成值 CSV 和保存原始字节。

![ESP32-C6 基本硬件信息](docs/images/esp32_c6.png)

| 输出模式 | 可调参数 | 默认值 |
| --- | --- | --- |
| 连续均匀分布 | 下限和上限 | `[0, 1)` |
| 正态分布 | 均值 μ 和标准差 σ | μ = 0，σ = 1 |

每组支持 1～1,000,000 个数，默认从标准正态分布（均值 0、标准差 1）生成 20 个数。每次生成都会重新从开发板采样。

## 使用

1. 使用带原生 USB Serial/JTAG（串口与调试）接口的 ESP32-C5 或 C6 开发板和可传输数据的 USB 线。首次使用请先[构建并烧录固件](#构建并烧录固件)。
2. 从 GitHub **Releases** 下载对应平台的 ZIP 并解压。Windows x64 用户双击 `ESP32-C6-Sampler.exe`，在浏览器中使用界面，完成后关闭程序窗口。macOS 用户打开 `ESP32-C6-Sampler.app`，使用已安装的 Chrome 或 Edge，点击“选择设备”并授权 USB 串口。
3. 选定设备，填写参数和数量。点击“＋ 添加参数组”可追加一组独立设置。点击“生成随机数”依次采样。在“CSV 预览”中选择单组或全部组，点击“复制到剪贴板”即可复制当前范围的所有行。每个参数组占一行，仅包含以英文逗号分隔的数值，按参数组顺序排列。
4. 在“生成值分布”的“查看结果”中切换组别，可查看图表、导出该组 CSV 或保存原始字节。

Windows 版已通过 ESP32-C6 实机采样。macOS 包中的 Rust WebAssembly（网页端可执行模块）已使用相同硬件样本与 Windows 输出核对。macOS 版尚未进行 Mac 实机 USB 测试、Apple 签名或公证。

## 构建并烧录固件

使用发布版时，可直接下载固件 ZIP，按[烧录指南](docs/flashing.md)选择芯片和串口。从源码构建请使用下列命令。

在仓库根目录执行以下命令。需要 Rust 稳定版（1.100 或更新版本）和 `espflash`。烧录会覆盖开发板上的现有应用。

```sh
rustup target add --toolchain stable riscv32imac-unknown-none-elf
cargo +stable install espflash --locked
espflash list-ports
```

**ESP32-C5** 使用以下命令编译并烧录。只需编译时使用 `cargo +stable build-c5`。

```sh
cargo +stable flash-c5
```

**ESP32-C6** 使用以下命令：

```sh
cargo +stable build --release --locked
espflash flash --chip esp32c6 --port COM7 target/riscv32imac-unknown-none-elf/release/TRNG
```

将 `COM7` 换成实际列出的端口。烧录完成后关闭占用该串口的串口监视器，再打开采样台。

## 采样与检验

固件通过 `esp-hal` 启用 SAR ADC（逐次逼近型模数转换器）作为连续熵源。上位机将原始字节按小端序读为 32 位整数，映射到均匀分布，或用 Box–Muller（博克斯–穆勒）变换生成正态样本。硬件熵源的工作条件见[乐鑫 ESP32-C6 随机数生成文档](https://docs.espressif.com/projects/esp-idf/en/stable/esp32c6/api-reference/system/random.html)。

界面分别对原始字节和生成值做卡方拟合优度检验，显著性水平为 5%。每组理论频数不足 5 时仅展示样本统计。检验结果说明本批频数与指定分布的相容程度，不能单独证明随机性或独立性。

## 项目目录

| 路径 | 内容 |
| --- | --- |
| `src/bin/main.rs`、`.cargo/` | 开发板 Rust 固件和 RISC-V 构建配置 |
| `desktop/src/` | Windows 串口服务、两端共用的分布转换代码和网页界面 |
| `desktop/assets/` | Windows 和 macOS 应用图标及 Windows 图标资源定义 |
| `desktop/macos/` | macOS 启动脚本和浏览器串口适配代码 |
| `desktop/build_windows.py`、`desktop/package.py` | 构建带图标的 Windows 程序，打包两个平台的发布文件 |

## 开发与发布

[开发文档](docs/development.md) 说明 Cargo 别名、固件与桌面的数据流、构建步骤和 Release 附件清单。
