# 开发与发布

所有示例均从仓库根目录执行。根目录的 Cargo 项目生成板上固件，`desktop/Cargo.toml` 是独立的桌面项目。两者各自提交 `Cargo.lock` 以记录依赖版本。

## 读懂 cargo +stable build-c5

| 部分 | 含义 |
| --- | --- |
| `cargo` | Rust 的构建和包管理工具。 |
| `+stable` | 由 rustup 解析，为本次命令选择稳定版工具链。 |
| `build-c5` | 本项目在 [Cargo 配置](../.cargo/config.toml) 的 `[alias]` 中定义的命令别名。 |

完整展开为一条命令：

```sh
cargo +stable build --release --locked --no-default-features --features esp32c5 --target-dir target/esp32c5
```

`--release` 启用发布构建配置。`--locked` 要求依赖与锁文件一致。`--no-default-features` 关闭项目默认的 C6 特性，`--features esp32c5` 为硬件驱动和引导程序选择 C5。`--target-dir` 指定独立产物目录，两个同名的固件可同时保留。两种芯片共用配置中的 RISC-V 编译目标。

| 操作 | ESP32-C5 | ESP32-C6 |
| --- | --- | --- |
| 仅编译 | `cargo +stable build-c5` | `cargo +stable build --release --locked` |
| 编译并烧录 | `cargo +stable flash-c5` | `cargo +stable run --release --locked` |

C6 的运行命令烧录后启动串口监视器，按 Ctrl+C 释放端口再采样。C5 别名指定了相应的烧录芯片，烧录完成后直接返回终端。

## 从界面追踪到固件

1. [网页](../desktop/src/index.html) 的参数组模板定义分布、均值或上下限及数量。首组和加号新增的组共用此模板。表单逐组发送生成请求，选中的结果决定图表和导出内容。
2. Windows 的[本地服务](../desktop/src/main.rs)处理设备枚举和生成请求。macOS 的[串口适配器](../desktop/macos/serial.js)通过浏览器访问串口，并调用由[同一 Rust 数学模块](../desktop/src/lib.rs)编译出的 WebAssembly。
3. [固件](../src/bin/main.rs)收到单字节命令 `R` 后，依次回传帧头 `C6TRNG1\n`、65,536 个原始字节和帧尾 `ENDTRNG\n`。这里的 `\n` 表示一个换行字节。C5 和 C6 共用该协议。

## 生成 Release 附件

在 Windows x64 上准备 Rust 稳定版（1.100 或更新版本）、MSVC C++ 构建工具、Windows SDK 和 Python 3.11 或更新版本。从根目录依次执行：

```sh
rustup target add --toolchain stable riscv32imac-unknown-none-elf x86_64-pc-windows-msvc wasm32-unknown-unknown
cargo +stable build-c5
cargo +stable build --release --locked
python desktop/build_windows.py
cargo +stable build --manifest-path desktop/Cargo.toml --lib --locked --release --target wasm32-unknown-unknown
python desktop/package.py
```

打包脚本从 `desktop/Cargo.toml` 读取版本，将两个桌面 ZIP、一个双芯片固件 ZIP 和 `SHA256SUMS.txt` 写入 `release/`。可用 PowerShell 的 `Get-FileHash release/*.zip` 与清单逐项核对。发布时上传清单所列的三个 ZIP 和清单本身。GitHub 自动提供标签对应的源码归档。

固件中间产物位于 `target/`，桌面中间产物位于 `desktop/target/`，历史本地文件位于 `local-archive/`。这些目录及 `release/` 已由 Git 忽略。源码目录保留两个 Cargo 项目、构建脚本和依赖锁文件。
