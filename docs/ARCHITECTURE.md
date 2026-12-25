# SealBox Core 架构

## 1. 分层原则

1. **引擎边界纯 C ABI（`engine/sealbox-engine-7z/include/sealbox_7z.h`）**
   - 直接薄封装 7-Zip v23+ 原生 COM 虚表接口（不绑死第三方高层枚举），启动时通过 `GetNumberOfFormats` + `GetHandlerProperty2` 动态发现所有格式、扩展名与魔数签名；天然支持 `mcmilk/7-Zip-zstd` 的 Zstd / Brotli / LZ4 / LZ5 / Lizard / Fast-LZMA2，也可零代码改动切回官方 7-Zip。
   - 任何 C++ 异常严禁跨越 FFI 边界，必须在边界统一转换为 `SbStatus` 错误码。
   - 严禁在热路径使用 `std::iostream` 或整包读入内存；桌面走 Win32 `HANDLE` / POSIX 底层流，Android 通过 `sb_archive_open_fd` 直连 SAF `ParcelFileDescriptor`。
2. **Core 持有全部重状态（`crates/sealbox-core`）**
   - 十万级压缩包条目索引通过 `VirtualTree` 驻留 Rust 堆内存，桌面 Slint 与 Android Kotlin 仅按可视窗口分页读取，避免跨语言拷贝大数组。
   - 敏感密码一律封装在 `SecretPassword`（`ZeroizeOnDrop`）中，防止内存残留和误打印日志。
3. **SDK 负责与界面无关的业务编排（`crates/sealbox-sdk`）**
   - `sealbox-desktop → sealbox-sdk → sealbox-core → sealbox-7z-sys`。SDK 执行开包、压缩、解压、预览、工具箱与密码本任务。普通压缩和隐私打包共用输入校验、密钥派生、取消和输出统计。
   - SDK 按需公开领域值对象和会话句柄，复用核心类型。进度和结果通过回调传递。工作线程不能依赖 Slint、平台窗口或桌面配置目录。错误日志统一使用 `summarize_error_for_log`。
   - CLI 与 UniFFI 各自直接依赖核心。Android 的接口类型及 Kotlin 绑定由 `sealbox-ffi` 负责。
4. **消费者边界**
   - [SealBox 产品仓](https://github.com/Agugu-official/SealBox)负责桌面、Android、操作系统集成和终端用户发行。桌面按版本标签依赖 SDK。Android 从同级检出的内核源码编译 UniFFI 和 7-Zip。
   - SDK 不接收窗口句柄。进度、取消和结果经已有回调返回，UI 负责切回事件线程及检查标签页是否仍有效。

## 2. 性能与体积预算

| 目标 | 体积预算（分发包） | 静默内存预算 | 冷启动目标 |
| :--- | :--- | :--- | :--- |
| Windows 便携版 / 安装包 | 6 – 12 MB | 15 – 35 MB | < 250 ms |
| Linux AppImage / Flatpak | 6 – 12 MB | 15 – 35 MB | < 250 ms |
| macOS Universal DMG | 10 – 18 MB | 20 – 40 MB | < 300 ms |
| Android `arm64-v8a` APK | 6 – 10 MB | 20 – 40 MB | < 300 ms |

### 基准测量口径

1. **可比条件锁定**：对比须锁定样本集、OS 页缓存冷热状态、并发度、提交 SHA 与构建变体（`full`/`foss`），以交错轮次抵消顺序与热降频影响；未知条件随结论列出，短测或小样本不外推为通用承诺。
2. **预热与异常全保留**：区分预热与稳态窗口但保留全量结果，严禁事后裁掉冷启动抖动、取消或报错样本；**快速失败（如密码错误或加密头校验速退）≠ 性能提升**。
3. **统计口径诚实**：严禁对多轮 P95/P99 取算术平均，或将分阶段中位数与不同条件提速百分比直接相加；严格区分单操作耗时与端到端墙钟、尝试速率与有效吞吐。
4. **缺口显性化与审慎归因**：不手改原始统计；基线或采样缺失标明未知 / `unavailable`，不臆测补零或下“无瓶颈”结论；掉速归因须交叉核对 I/O、线程池与引擎层。

## 3. 并发试密架构

- **无子进程开销**：所有试密通过进程内 `7z.dll` / `7z.so` 执行。
- **双模式快速探测**：
  - 加密头（7z `-mhe=on` / RAR5 加密文件名）：纯头校验，错误立即返回；
  - 非加密头：由 `pick_fastest_probe_entry` 选取包内最小非空加密文件进行纯内存解压验证（零磁盘写入）。
- **受控并发 + 即时取消**：按 `score_candidate` 优先级排序后送入有界 `rayon` 线程池；首个命中立即触发共享 `CancelToken` 终止剩余探测。

## 4. 分平台 Release 与开源合规策略

- 自有代码采用 `Apache-2.0 OR MIT`。UniFFI 为 MPL-2.0。动态加载的 7-Zip 及各编解码器适用各自的条款，见[第三方声明](../THIRD_PARTY_NOTICES.md)。
- **构建变体分离**　从顶层包启用 `foss`。SDK、Core 和底层绑定逐层传递特性，构建脚本据此设置 CMake 的 `SEALBOX_ENABLE_UNRAR`。混合选择会在编译期报错。
  - `full` 发行版：包含 UnRAR/RAR5 解压支持（GitHub Releases / 官网分发）；
  - `foss` 发行版：仅含 OSI 纯开源编解码器（适配 F-Droid 等纯开源渠道）。
- Windows x64 和 Linux x64 的发布包各有两种变体。每包包含 CLI、对应动态库、许可文件和第三方声明，Windows 另带图形与控制台两个 SFX 模块。macOS 仅在手动选择时构建预览。
- 发布标签必须等于工作区版本加 `v` 前缀。工作流先加载随包动态库，比较两轨的动态库，再发布四个文件与 `SHA256SUMS.txt`。同名发布不覆盖。
- 仓库不编译桌面、Shell 扩展或 Android 安装包。上面的分发预算供产品端做集成回归核对。
