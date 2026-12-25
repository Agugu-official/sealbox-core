# SealBox Core 工作入口

本仓维护 C++17 适配层和 Rust 内核。桌面、系统外壳和 Android 客户端归属 [SealBox 产品仓](https://github.com/Agugu-official/SealBox)。

| 任务 | 先读 |
| --- | --- |
| 分层、预算、平台和许可策略 | [架构](docs/ARCHITECTURE.md) · [第三方声明](THIRD_PARTY_NOTICES.md) |
| 路径、编码、归档落盘和系统兼容性 | [历史防御矩阵](docs/HISTORICAL_PITFALLS.md) |
| C ABI、动态库或 C++ 适配 | [C 头文件](engine/sealbox-engine-7z/include/sealbox_7z.h) · [Rust 绑定](crates/sealbox-7z-sys/src/lib.rs) · [构建脚本](crates/sealbox-7z-sys/build.rs) |
| 归档、密码本和 CLI | [核心](crates/sealbox-core/src/lib.rs) · [CLI](crates/sealbox-cli/src/main.rs) |
| 客户端任务和错误摘要 | [SDK](crates/sealbox-sdk/src/lib.rs) · [worker](crates/sealbox-sdk/src/worker.rs) |
| Android、取消与进度 | [UniFFI](crates/sealbox-ffi/src/lib.rs) · [回调](crates/sealbox-ffi/src/callbacks.rs) |
| 结构调整与技术取舍 | 产品仓的 [repo-hygiene](https://github.com/Agugu-official/SealBox/blob/main/.agents/skills/repo-hygiene/SKILL.md) 和 [second-opinion](https://github.com/Agugu-official/SealBox/blob/main/.agents/skills/second-opinion/SKILL.md) |

## 工程红线

- 直接封装 7-Zip v23+ COM 虚表。改变 `sealbox_7z.h` 时必须同步 C++ 各源文件和 Rust 绑定。C++ 异常在 C ABI 内转换为 `SbStatus`。CMake 始终用 Release 与 MSVC /MD 对齐。热路径用流或文件描述符，禁止整包读入和 `std::iostream`。
- `VirtualTree` 等重状态留在核心。解压落盘必须经 `security::sanitize_archive_path`。`SecretPassword` 析构清零，禁止把 `expose()` 写到日志、错误、panic 或普通持久化字符串。密码本使用 bundled SQLite、Argon2id、AES-256-GCM，不引入 SQLCipher、OpenSSL 和重运行时。
- SDK 无 UI 依赖，选择性导出领域类型并承担后台编排。CLI 和 FFI 直接使用核心。变动 FFI 需与产品仓 Kotlin 调用点对照验证。
- 自有源码 `Apache-2.0 OR MIT`。Full 含 unRAR 限制，FOSS 禁止编入 RAR 处理器。各顶层包透传 `foss`，`SEALBOX_ENABLE_UNRAR` 与所加载的动态库必须同轨。
- 检索优先使用 `git grep`，避开 `vendor/7zip`、`build` 和 `target`。移动、重命名、删除顶层目录或改变 Cargo 依赖与 profile、构建脚本、CMake、工作流、忽略规则前，说明影响和验证方案并取得授权。临时进度与推断不得写入仓库规则和文档。

## 验证与提交

1. 记录起始 HEAD 和已有改动。见 [README](README.md) 的双轨编译与实测命令。另跑 `cargo check --workspace --locked` 和 `cargo check -p sealbox-cli --release --locked`。
2. 改动引擎时分别用 `cmake -S engine/sealbox-engine-7z -B build/engine -DSEALBOX_ENABLE_UNRAR=ON` 和 `cmake -S engine/sealbox-engine-7z -B build/engine-foss -DSEALBOX_ENABLE_UNRAR=OFF` 配置，再分别执行 `cmake --build <目录> --config Release`。
3. 归档、引擎和 FFI 的测试必须加载真实库并带 `-- --nocapture`。缺少动态库或 SFX 时会打印 `Skipping`，不计为通过。Windows 需看到 Core、CLI、SDK 与 FFI 四组引擎标记，Unix 检查 CLI、SDK 与 FFI。禁止用空断言替代实测，区分源码推断与运行结果。
4. 主工作树保持 `main`，禁止切分支、全局 `git stash` 和 `git add -A`。多会话优先用独立 worktree。完成验证后仅经 `node scripts/safe-git.mjs submit --message ... --file ...` 逐文件提交，核对本地与远端 main，不夹带凭据、临时产物和无关修改。发布前核对标签、资产和校验文件，禁止覆盖既有版本。
