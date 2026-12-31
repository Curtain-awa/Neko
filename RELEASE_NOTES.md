## 修复

- 修复 `neko.exe` 误用 CUI 子系统导致启动出现黑色 cmd 控制台窗口：恢复 `#![cfg_attr(windows, windows_subsystem = "windows")]`，PE subsystem = 2（GUI）；`rsko-cli.exe` 仍为 CUI（命令行工具）。

# Neko 0.3.5 发布说明

日期：2026-12-31

## 版本基线
- 代码基线：**上游 rsko dev 分支 v0.3.5**（`Cargo.toml` 根版本 0.3.5）。
- 在 dev 全部功能之上移植 Neko 0.2 的专属能力；旧 main 分支的文档/资源同步方式已废弃。
- 同步矩阵与差异详见 [docs/SYNC-UPSTREAM-DEV.md](docs/SYNC-UPSTREAM-DEV.md)。

## 亮点
- **上游 dev 0.3.5 全量功能**：原生扩展 ABI v2（SDK、C 头文件、三个示例）、WASM 沙箱扩展接口、
  WebGPU/wasm32 源码与构建脚本、图片/GLSL/视频背景、`rsko-cli`、man 手册、bash/fish/zsh 补全、
  正则查找/链接、概览（堆叠卡片 + 3D 立方体 + FXAA/TAA）、Unix server/标签页转移/跨窗口拖拽、
  可配置快捷键与扩展文档（含英文）。
- **Neko 专属**：
  - 品牌与图标：新 Neko 图标包（深海军蓝圆角 + 绿色 `$>` + `Neko |`）替换旧 cat 图标与上游 Logo，
    用于 PE 资源、窗口/任务栏图标、README、web favicon；窗口标题默认 `Neko`。
  - 内置字体：JetBrainsMono Nerd Font ×4、Noto Sans Mono CJK SC、Fira Code Regular/Bold。
  - fastfetch 2.73.1 启动屏（中文标签、蓝色 Windows 徽标、Kitty 配色、仅 C: 盘）+ 内置欢迎横幅回退。
  - Kitty 默认主题 + 7 个预设；快捷键完全可自定义（含 Neko 0.2 字段兼容）。
  - Panel / SSH 会话管理器（Ctrl+Shift+P）、命令面板（Ctrl+Shift+K）、`help neko` / `setting neko` /
    `setting neko off` / `new-tab` / `new-window` / `close-tab` / `happy-new-year`。
  - 首次启动询问与 Windows 拦截集成（HKCU：App Paths、文件夹/磁盘右键、经典第一层菜单、
    AutoRun 包装与备份恢复），`--install-integration` / `--uninstall-integration`。
  - Windows 多窗口 server/client（命名管道 `neko-server`、`--server` / `--client` / `--client --tab`）、
    Manager 单进程多窗口、Panel 跨窗口切换、多窗口全局概览与跨窗口拖拽/撕出。
  - Kitty Graphics Protocol（f=24/32/100、分块、查询、删除）+ `src/png.rs` + 侧信道
    `neko-kitty` + `tools/neko-kitty.py`；SSE2/SSSE3 SIMD 辅助。
  - Windows 默认 shell 为 `cmd.exe`（更快），默认 `opacity=0.55`、`backdrop="acrylic"`、无边框圆角。
  - **元旦快乐 2027 彩蛋**：`happy-new-year` / `元旦快乐` 命令；2026-12-31 至 2027-01-03（UTC+8）
    期间欢迎屏/fastfetch/面板/全局概览显示 `🎉 元旦快乐 2027 · Happy New Year 2027 🎉`。

## 验证记录（Windows 11，GNU 工具链，2026-12-31）
- `cargo check --offline --release -p rsko`：通过（仅 warning）。
- `cargo build --release --offline -p rsko`：通过，最终产物 `rsko.exe`（46,310,912 字节）与
  `rsko-cli.exe`（5,147,648 字节）；在修复 OSC 7 路径解析与 wasm 可移植条件编译后重新构建。
- `cargo test --offline --release -p rsko`：**根包 118 passed / 0 failed，rsko-cli 5 passed / 0 failed**
  （共 123 项）。测试时设置 `RSKO_GLSLANG=<repo>/glslangValidator.exe`（GLSL 450 用例依赖它）。
  为在 Windows/内置字体环境下通过，对 4 个上游测试做了平台适配：Fira Code 连字宽度断言、ZWJ emoji
  字体能力探测、POSIX shell 命令安装用例在 Windows 跳过、OSC 7 Windows 路径与链接测试使用原生路径。
  Windows 上不编译部分 `#[cfg(unix)]` 测试，所以数量少于上游 Linux 的 129 项。
- fastfetch 冒烟：`fastfetch.exe --pipe false --config fastfetch/fastfetch.jsonc` 正常输出中文
  系统/主机/内核/终端外壳/显示器/处理器/显卡/内存/磁盘等信息，蓝色 Windows 徽标与 Kitty 配色，
  磁盘仅请求 C: 盘（输出记录在构建日志 `G:\neko-build\ff-test.txt`）。
- GUI 冒烟：`NEKO_NO_UI=1 neko.exe --config rsko.toml` 启动后进程存活 10 秒且 Responding=true，
  日志显示 `rsko 0.3.5 ready ... gpu Microsoft Basic Render Driver (Dx12)`、字体为内置
  JetBrainsMono Nerd Font + 中文回退、窗口主标题为 fastfetch 的 cmd 命令（说明启动屏已执行）。
  本机 GPU 为 Microsoft Basic Render Driver（WARP 软件渲染），因此未对真实 GPU 下的透明/亚克力
  视觉效果做截图验收。
- 拦截集成：先用 `reg export` 快照 HKCU 的 App Paths、Command Processor、Neko、经典 CLSID 与三个
  OpenInNeko 键；`NEKO_NO_UI=1 neko.exe --install-integration` 后确认 App Paths 指向本 exe、AutoRun
  被串联追加、`neko-autorun.cmd` 生成、经典菜单键存在；`--uninstall-integration` 后确认相关值被
  移除（旧 Neko 的 PrevAutoRun=__NEKO_NONE__ 会清空 AutoRun，这是 Neko 0.2 既有语义）；随后
  `reg import` 恢复原始快照。测试只在本机进行并已复原，不影响已安装的旧版集成。
- wasm32 构建：`cargo check --offline --release --target wasm32-unknown-unknown --bin rsko` 通过；
  `cargo build --offline --release --target wasm32-unknown-unknown --bin rsko` 通过（约 12 分钟），
  `wasm-bindgen --target web --no-typescript --out-dir web --out-name rsko` 通过，产物
  `web/rsko.js`（91,628 字节）与 `web/rsko_bg.wasm`（3,985,359 字节）。未在浏览器中运行。
- 打包：`neko-windows-x86_64.zip` 包含 exe、`rsko-cli.exe`、`glslangValidator.exe`、
  `neko-autorun.cmd`、`fastfetch/`、`licenses/`、文档、示例、shader、tools、源码、web 构建产物与许可证文件。

## 未验证 / 限制
- **wasm32 / WebGPU 浏览器版已构建，但未在真实浏览器中做运行时验证**：本次构建手动安装了
  wasm32-unknown-unknown 标准库（Rust 1.99.1）与 wasm-bindgen-cli 0.2.131，
  `cargo build --release --target wasm32-unknown-unknown --bin rsko` 成功，wasm-bindgen 生成
  `web/rsko.js`（91,628 字节）与 `web/rsko_bg.wasm`（3,985,359 字节）。浏览器端的 WebGPU/Canvas2D/
  WebSocket PTY 交互、Neko 覆盖层在浏览器中的行为未实测；浏览器版不支持 PNG Kitty Graphics
  （f=100），仅原始 RGB/RGBA 可用。
- 原生扩展 ABI v2 的 Windows 动态库加载未在本环境完成真实桌面扩展端到端测试；上游示例源码与
  SDK 保留，Linux 上可按 `docs/extensions.md` 测试。
- Unix 的 server/标签页转移、Wayland 嵌套合成器示例、Linux 透明/剪贴板等未在本 Windows 环境测试。
- 官方 Windows 默认终端（Console Handoff）与官方“在终端中打开”动词未实现/未拦截。
- Kitty Graphics 文件/共享内存传输（`t=f/s`）、动画与完整 placement 管理未实现；Windows 侧信道
  需脚本/命名管道。
- 多窗口时概览为 Neko 全局卡片视图（非上游 3D 立方体/堆叠卡片）；单窗口仍用上游概览。
- `cargo test` 未覆盖 GUI/透明/多窗口/拦截集成的真实桌面行为；Windows 上以冒烟脚本验证。
- 多出的 57 条编译 warning 主要为 `#[cfg(unix)]` 代码在 Windows 构建下的 dead_code（上游原有 +
  Neko 新增），不影响功能。

## 许可证
- 本版本原创部分：Copyright (c) 2026 Curtain，MPL-2.0（见 [LICENSE](LICENSE)）。
- 上游 rsko：https://github.com/mifongjvav/rsko ，Copyright (c) 2026 mifongjvav and contributors，
  MPL-2.0；原始许可证见 `licenses/LICENSE-rsko`；修改说明见 [NOTICE](NOTICE)。
- 图标由项目作者提供（Neko icon pack）。
- 内置 fastfetch 2.73.1（MIT）+ Lua 5.5（MIT）；JetBrainsMono Nerd Font / Noto Sans Mono CJK SC /
  Fira Code（SIL OFL 1.1）；glslangValidator（BSD-3-Clause）；新增 Rust 依赖（image、png、
  serde_json、sha2、libloading、libz-sys、regex、web-time、windows 0.58、windows-sys 0.61、
  freetype-sys-nopng、wasm 相关 crate 等）与扩展 SDK/示例的许可证见
  [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md)。
