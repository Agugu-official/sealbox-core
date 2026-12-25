# SealBox Core

SealBox 的原生压缩包引擎、Rust SDK、CLI 和 UniFFI 绑定。界面与系统集成位于 [SealBox](https://github.com/Agugu-official/SealBox)。

| 目录 | 用途 |
| --- | --- |
| [engine/sealbox-engine-7z](engine/sealbox-engine-7z) | 动态加载 7-Zip 的 C++17 适配层，向 Rust 提供 C ABI |
| [sealbox-7z-sys](crates/sealbox-7z-sys) | 绑定、CMake 编译和功能开关 |
| [sealbox-core](crates/sealbox-core) | 归档、虚拟目录树、预览与本地密码本 |
| [sealbox-sdk](crates/sealbox-sdk) | 面向客户端的后台任务、进度、取消和结果 |
| [sealbox-cli](crates/sealbox-cli) | 命令行程序 `sealbox` |
| [sealbox-ffi](crates/sealbox-ffi) | Android 使用的 UniFFI 接口 |

## 构建与测试

准备稳定版 Rust、CMake、C++17 编译器和 Git。Windows 需要 Visual Studio 的 C++ 桌面开发组件，Linux 需要 GCC、G++ 和 Make。首次运行原生脚本时会获取固定版本的 [7-Zip-zstd](https://github.com/mcmilk/7-Zip-zstd/tree/v26.05-v1.5.7-R1)。

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-7z.ps1 -BuildSfx
powershell -ExecutionPolicy Bypass -File scripts/build-7z.ps1 -BuildSfx -Foss
```

Linux 在仓库根目录运行以下命令。

```sh
bash scripts/build-7z.sh
bash scripts/build-7z.sh --skip-clone --foss
```

以下命令验证两种变体，CLI 的 Release 输出分别在 `target/release` 和 `target/foss/release`。

```sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked -- --nocapture
cargo test --workspace --locked --features foss -- --nocapture
cargo build --release --locked -p sealbox-cli
cargo build --release --locked --target-dir target/foss -p sealbox-cli --features foss
```

Windows 用 `target/release/sealbox.exe --sevenzip-lib build/native/win-x64/7z.dll info` 查看实际加载路径与格式数。Linux 使用 `target/release/sealbox --sevenzip-lib build/native/linux-x64/7z.so info`。其他子命令见 `sealbox --help`。FOSS 目录带 `-foss` 后缀。测试日志出现 `Skipping` 表示缺少对应原生文件。

## 客户端接入

```toml
[dependencies]
sealbox-sdk = { git = "https://github.com/Agugu-official/sealbox-core.git", tag = "v0.1.0" }

[features]
foss = ["sealbox-sdk/foss"]
```

客户端应提交 `Cargo.lock`，在 CI 使用 `--locked`，并选用同一版本、同一变体的动态库。桌面从 [Releases](https://github.com/Agugu-official/sealbox-core/releases) 获取 Windows x64 ZIP 或 Linux x64 tar.gz。每个包都带有 CLI、动态库和许可声明，Windows 还包含 `7z.sfx` 和 `7zCon.sfx`。下载后按 `SHA256SUMS.txt` 核对。macOS 只在手动选择时构建预览。

将产品仓和本仓放在同一父目录后，在产品仓执行 `powershell -ExecutionPolicy Bypass -File scripts/stage-app.ps1 -Config Debug -LocalCoreDir ../sealbox-core`。本地修改 SDK 时还需使用产品仓的 Cargo 补丁示例。Android 由产品仓的 `android/scripts/build-android-native.ps1` 调用本仓的 NDK 源码和 FFI。

## 许可

自有源码可选 [Apache-2.0](LICENSE-APACHE) 或 [MIT](LICENSE-MIT)。UniFFI 使用 MPL-2.0，动态加载的 7-Zip 主要使用 LGPL-2.1-or-later。Full 含 unRAR 限制，FOSS 排除相应处理器。详见[第三方声明](THIRD_PARTY_NOTICES.md)、[架构](docs/ARCHITECTURE.md)和[历史兼容性说明](docs/HISTORICAL_PITFALLS.md)。
