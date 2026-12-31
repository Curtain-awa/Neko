# Neko（rsko 0.3.5）

<p align="center">
  <img src="assets/icon.svg" width="112" alt="Neko 图标">
  <br>
  <img src="assets/wordmark.png" width="360" alt="Neko">
</p>

中文 | [English](README.en.md)

[![License](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.3.5-informational.svg)](Cargo.toml)
![Rust](https://img.shields.io/badge/rust-1.88%2B-orange.svg)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20WebGPU-lightgrey.svg)

Neko 是 [rsko](https://github.com/mifongjvav/rsko) 的 Windows 优先分支。当前版本 **0.3.5** 直接以
**上游 dev 分支 v0.3.5** 为代码基线（同步状态见 [docs/SYNC-UPSTREAM-DEV.md](docs/SYNC-UPSTREAM-DEV.md)），
并移植了 Neko 0.2 的全部专属能力。它用 Rust + wgpu 编写，支持单窗口多标签页、堆叠卡片 / 3D 立方体
概览、无限回滚、正则查找、Sixel 与 Kitty Graphics 图片、终端内 GLSL 着色器、图片/GLSL/视频背景、
原生动态库扩展（ABI v2）与 WASM 沙箱扩展接口。本仓库许可证为 MPL-2.0，修改与来源见
[NOTICE](NOTICE)、[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md)。

## 功能

- **GPU 渲染**：wgpu 线性光 HDR 管线（Windows DX12、Linux Vulkan/GLES、WebGPU 源码）；FreeType 字体、
  rustybuzz 连字、Nerd Font/CJK/Emoji 回退；方块/制表符程序化绘制；Sixel；Windows DirectComposition
  透明交换链与 DWM Mica/Mica Alt/Acrylic 背景。
- **终端**：常用 VT/ANSI、真彩色、备用屏、括号粘贴、同步输出 2026、Kitty 键盘协议、鼠标上报、
  宽字符/组合字符、DECSCUSR、焦点/像素/颜色查询、OSC 52/8/7/133。
- **查找与链接**：`Ctrl+Shift+F` 增量查找（正则、大小写、整词、OSC 133 命令块范围）；URL 与本地
  路径悬停波浪线，`Ctrl+单击` / `open_link` 打开；复制路径与命令输出。
- **标签页与概览**：`Ctrl+Shift+H` / `Ctrl+Shift+O` 打开概览，默认堆叠卡片、按 `S` 切换 3D 立方体；
  实时标签预览、标签旋转动画、FXAA/TAA；Unix 下可把标签页拖成独立窗口或移到其他 rsko 窗口。
- **背景与进入动画**：默认关闭；按标签页配置图片、GLSL 或视频（需要 `ffmpeg` / `ffprobe`）背景，
  支持 cover/contain/stretch/center/tile、位置、偏移、缩放、透明度、压暗、模糊，以及进入/切换标签
  时的弹簧缩放与渐入。
- **动效**：Neovide 风格光标弹簧、拖尾与粒子；平滑滚动；新文本淡入；ANSI 闪烁淡入淡出；固定节奏
  帧提交（`frame_pacing` / `frame_rate`）。
- **终端内 GLSL shader**：`rsko-cli shader` 在终端网格中实时渲染 fragment shader；协议与示例见
  [docs/custom-shaders.md](docs/custom-shaders.md)。
- **原生扩展 ABI v2**：动态库扩展可热改配置、拦截输入输出、操作标签页并绘制覆盖层（含
  `frame.overlay_images` 与 `on_mouse_*` 钩子）；SDK 在 `sdk/rsko-ext`，C 头文件
  `include/rsko_ext.h`，示例 `examples/extension-demo`、`extension-notify`、
  `extension-wayland-wm`；文档 [docs/extensions.md](docs/extensions.md)。
- **WASM 沙箱扩展**：`src/extensions_wasm.rs` 为浏览器/受限后端提供空实现；原生扩展在 WASM 下不可用。
- **辅助工具**：`rsko-cli`（Sixel 图片输出、GLSL shader DCS、ANSI 测试、嵌套 Wayland WM 开关）；
  man 手册（`man/rsko.1`、`man/rsko-cli.1`）、bash/fish/zsh 补全（`tools/`）、桌面条目。
- **WebGPU / wasm32 浏览器构建**：`src/*_wasm.rs`、`web/` 与 wasm 依赖随源码提供；构建说明见下文。
  本发布包已包含构建产物 web/rsko.js 与 web/rsko_bg.wasm（wasm32-unknown-unknown + wasm-bindgen 0.2.131），但未在真实浏览器内做运行时验证（详见“已知限制”）。
- **Neko 品牌与图标**：窗口标题默认 `Neko`；新图标包（深海军蓝圆角底 + 绿色 `$>` + 浅灰
  `Neko |`）用于 PE 资源、窗口/任务栏图标、README 与 web favicon；桌面条目保持 `rsko` app-id/图标名
  以兼容上游。图标由项目作者提供。
- **内置字体**：JetBrainsMono Nerd Font（Regular/Bold/Italic/BoldItalic）、Noto Sans Mono CJK SC、
  Fira Code Regular/Bold 直接编译进 exe，无需系统字体；回退链可配置，`[font] family` 可用
  `"Fira Code"`。许可证见 `licenses/OFL-*.txt`。
- **fastfetch 启动屏**：随发布包附带 fastfetch 2.73.1 + `lua55.dll` + 中文配置
  `fastfetch/fastfetch.jsonc`（蓝色 Windows 徽标、Kitty 配色、仅显示 C: 盘）。普通启动（未给 `-e`）
  时在 shell 提示符前以 `--pipe false` 运行；找不到 fastfetch 时回退内置欢迎横幅。
- **主题**：默认 Kitty 主题；`[colors] theme` 可选 `kitty`、`catppuccin-mocha`、`dracula`、
  `gruvbox-dark`、`nord`、`tokyo-night`、`solarized-dark`，显式颜色字段覆盖预设。
- **快捷键完全可自定义**：`[keybindings]` 控制 Panel、命令面板、概览、标签、复制等；默认值见
  [docs/keybindings.md](docs/keybindings.md) 与 [docs/COMMANDS.md](docs/COMMANDS.md)；兼容 Neko 0.2 的
  `cube`（`overview` 别名）、`copy_alt`、`copy_alt2`。
- **Panel / SSH 会话管理器**（默认 `Ctrl+Shift+P`）：列出所有窗口的标签与 `[[ssh.profiles]]`
  （name/host/user/port/identity）；`Enter` 切换标签或打开 SSH 新标签，`N` 新建标签，`X` 关闭，
  `Esc` 返回。
- **命令面板**（默认 `Ctrl+Shift+K`）：`Tab` 补全并循环候选；命令 `help neko`、`setting neko`、
  `setting neko off`、`new-tab`、`new-window`、`close-tab`、`happy-new-year`。详见
  [docs/COMMANDS.md](docs/COMMANDS.md)。
- **Windows 首次启动询问与拦截集成**（仅 HKCU）：首次正常启动询问“是否将 Neko 设为默认终端？”
  （是：安装集成并重启 explorer；否：不修改；两者都记录 `HKCU\\Software\\Neko\\FirstRunDone=1`）；
  `--install-integration` / `--uninstall-integration` 显式开关；`NEKO_NO_UI=1` 跳过弹窗/重启。
  集成包含 App Paths（cmd.exe → neko.exe）、文件夹/背景/磁盘右键“在 Neko 中打开”（`-C "%V"`）、
  Win11 第一层经典右键菜单、AutoRun 无参数 cmd 拦截（`neko-autorun.cmd`，保留/恢复原 AutoRun 并串联）。
  PTY 设置 `NEKO_INSIDE=1` 防止递归。详见 [docs/INTERCEPTION.md](docs/INTERCEPTION.md)。官方“默认终端”
  COM/condrv 交接未实现（单 exe 不可行，见 [docs/WINDOWS-DEFAULT-TERMINAL.md](docs/WINDOWS-DEFAULT-TERMINAL.md)）。
- **Windows 多窗口 server/client**：一个进程（`src/app/manager.rs`）管理多个窗口；`--server` 常驻、
  `--client` / `--client --tab` 通过命名管道 `\\\\.\\pipe\\neko-server` 请求新窗口/标签；裸启动在没有
  server 时自动成为 server。Panel 跨窗口切换与多窗口全局概览（所有窗口标签卡片、跨窗口切换/关闭、
  `N`/`X`、拖拽卡片到其他窗口或窗口外撕出新窗口）依赖此 server。**单窗口时概览仍使用上游的堆叠
  卡片 / 3D 立方体。**
- **Kitty Graphics Protocol**：APC 解析（`src/term/parser.rs` 的 APC 提取 + `handle_kitty_apc`），
  原始 RGB/RGBA（`f=24/32`）、PNG（`f=100`，自己的 `src/png.rs` + `libz-sys`）、base64 分块
  （`m=1`）、查询（`a=q` 回 `OK`）与删除。Windows 下 ConPTY 会剥离 APC，因此额外提供命名管道
  `\\\\.\\pipe\\neko-kitty` 侧信道与 `tools/neko-kitty.py`（PNG 透传，其它格式用 Pillow 转换）。
- **SIMD 辅助**：`src/simd.rs` 的 SSE2 ESC 查找与 SSSE3 RGB→RGBA 扩展（x86_64，含标量回退；随源码
  提供自测，不属于 GUI 自动化）。
- **Windows 默认 shell**：`cmd.exe`（`%COMSPEC%`）优先，启动更快；仍可在 `[shell]` 配置
  `program` / `args` 改用 PowerShell 等。Unix 仍使用 `$SHELL`。
- **透明亚克力**：Windows 默认 `opacity = 0.55`、`backdrop = "acrylic"`、无边框圆角
  （`decorations = false`），DX12 + DirectComposition 透明交换链；也支持 `mica` / `mica_alt`。
- **彩蛋（元旦快乐 2027）**：命令面板 `happy-new-year` / `元旦快乐` 显示祝福与 ASCII 艺术；
  2026-12-31 00:00 至 2027-01-03 00:00（UTC+8）期间欢迎屏、fastfetch 前输出、命令面板与全局概览
  还显示 `🎉 元旦快乐 2027 · Happy New Year 2027 🎉`。详见下文“彩蛋”与 [docs/COMMANDS.md](docs/COMMANDS.md)。

## 快速开始

依赖 Rust 1.88+。Linux 需要 FreeType 2、fontconfig、Wayland 客户端库以及 Vulkan 或 OpenGL ES 驱动；
Windows 可用 GNU 工具链（w64devkit 的 gcc）+ 内置 FreeType 构建。

```bash
cargo build --release            # 当前平台
cargo build --release --offline  # Windows（GNU 工具链）
# 产物：target/release/rsko.exe 与 target/release/rsko-cli.exe
```

本发布包的 `neko.exe` 由该源码在 Windows 11 上以 `x86_64-pc-windows-gnu` 构建，与同目录的
`rsko-cli.exe`、`glslangValidator.exe`、`neko-autorun.cmd`、`fastfetch/` 一起分发。
`rsko-cli` 会一并构建；Windows 下完整 GLSL 编译需要 `glslangValidator.exe`（放 exe 同目录或设
`RSKO_GLSLANG`），缺失时回退 naga。Linux 首次启动会在 `$XDG_DATA_HOME` 写入
`applications/rsko.desktop` 与 hicolor 图标，可用 `RSKO_NO_DESKTOP_INTEGRATION=1` 禁用。

### Windows（实验性）

`cargo build --release` 后运行 `target\\release\\rsko.exe`（发布包中为 `neko.exe`）。
默认使用内置 JetBrainsMono Nerd Font + Noto Sans Mono CJK SC、`cmd.exe`（COMSPEC）、
`opacity = 0.55`、`backdrop = "acrylic"`、无边框（`decorations = false`）；Windows 10 自动回退为
Acrylic 客户区模糊。GPU 后端按 DX12 → Vulkan → OpenGL 探测，可用 `WGPU_BACKEND` 指定。完整 GLSL
编译需要 exe 同目录的 `glslangValidator.exe` 或 `RSKO_GLSLANG`。首次启动会弹出默认终端询问；随附
`fastfetch/` 目录必须与 exe 放在一起（删除后使用内置欢迎横幅）；`--server` / `--client` /
`--client --tab` 与 `--install-integration` / `--uninstall-integration` 见“命令行与环境变量”。
崩溃后若有残留 server 进程，请在任务管理器中结束。

### 浏览器（WebGPU / wasm32，实验性）

浏览器需支持 WebGPU，并通过 HTTP(S) 访问（剪贴板 API 需要 `localhost` 或 HTTPS）。构建需要
`wasm32-unknown-unknown` 与和 `Cargo.lock` 匹配的 `wasm-bindgen-cli`：

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
./web/build.sh
python3 web/serve.py 8080
```

- `http://localhost:8080/?pty=/ws`：连接本地真实 shell（`web/serve.py` 提供静态页面并把 `/ws` 桥接到 PTY）。
- `http://localhost:8080/`：使用内置演示 shell（`help` 查看命令）。
- `web/serve.py` 使用 `fcntl`/`pty`（POSIX 专用），Windows 上请在 WSL/Linux 运行它来桥接真实 shell；
  仅看演示 shell 可在 `web/` 下用 `python -m http.server 8080` 静态托管（不含 `/ws` PTY 桥）。
- 页面启动时读取 `/rsko.toml`（`?config=URL` 可覆盖）；配置修改后刷新页面生效。
- 浏览器版使用 Canvas2D 字体；没有 `glslangValidator` 时回退 naga GLSL 前端；原生扩展、Client/Server、
  跨窗口标签页拖拽、Neko Panel/命令面板/拦截集成都不可用。

> **状态说明**：已在本构建环境安装 wasm32-unknown-unknown 标准库与 wasm-bindgen-cli 0.2.131，
> `cargo build --target wasm32-unknown-unknown --bin rsko` 与 wasm-bindgen 均成功，生成
> `web/rsko.js`（约 92 KB）与 `web/rsko_bg.wasm`（约 4.0 MB，含绑定胶水）。尚未在真实浏览器中做
> 交互/WebGPU 运行时验证；浏览器版的 PNG Kitty Graphics（f=100）不可用（会回退为错误信息，
> 仅原始 RGB/RGBA f=24/32 可用）。

## 配置

首次运行会生成 `$XDG_CONFIG_HOME/rsko/rsko.toml`（Linux，默认 `~/.config/rsko/rsko.toml`）或
`%APPDATA%\\rsko\\rsko.toml`（Windows）。仓库中的 [rsko.toml](rsko.toml) 是带中文注释的完整默认配置；
修改后约 0.4 秒热重载（`shell` 与透明/不透明切换需要重启，详见文档）。全部选项、热重载规则与
透明/模糊说明见 [docs/configuration.md](docs/configuration.md)；快捷键见
[docs/keybindings.md](docs/keybindings.md)；Neko 命令/Panel/SSH/彩蛋见 [docs/COMMANDS.md](docs/COMMANDS.md)；
Windows 拦截集成见 [docs/INTERCEPTION.md](docs/INTERCEPTION.md)；扩展见 [docs/extensions.md](docs/extensions.md)；
上游同步矩阵见 [docs/SYNC-UPSTREAM-DEV.md](docs/SYNC-UPSTREAM-DEV.md)。

SSH 配置示例（Panel 内选择后按 Enter 打开新标签并连接）：

```toml
[[ssh.profiles]]
name = "我的服务器"
host = "example.com"
user = "curtain"
port = 22
identity = "C:/Users/you/.ssh/id_ed25519"
```

旧 Neko 0.2 配置的 `borderless`、`backdrop`、`cube`、`copy_alt`、`copy_alt2` 仍可读取。

## 命令行与环境变量

```text
neko.exe [--config FILE] [-C DIR] [-e COMMAND...]
neko.exe --server [--config FILE] [--client] [--client --tab]
neko.exe --install-integration | --uninstall-integration
rsko [--config FILE] [-C DIR] [-e COMMAND...] [--server] [--socket PATH]   # Unix
rsko-cli <image|shader|ansi-test|wm> ...
```

- `RSKO_GPU_POWER=high|low|auto` 控制 GPU 电源偏好，`WGPU_BACKEND` 指定后端（如 `dx12`）。
- `RSKO_GLSLANG` 指定 `glslangValidator` 路径；`RUST_LOG=rsko=debug` 打开调试日志。
- `NEKO_NO_UI=1`：跳过首次启动与集成开关的弹窗/explorer 重启（自动化用）。
- `neko.exe /c ...`、`/k ...`：兼容 App Paths 拦截，等价于 `neko.exe -e cmd.exe /c ...`。
- Unix 首次启动会自动在后台启动 `rsko --server`，后续启动由服务端 fork 新窗口；细节见
  `man ./man/rsko.1`。Windows 上裸启动则成为常驻 server（见上文多窗口）。

## 测试与开发

```bash
cargo test --locked                    # 单元测试（根包 + rsko-cli）
cargo test --locked -p extension-wayland-wm
cargo build --release --locked
./target/release/rsko-cli ansi-test
```

本次发布在 Windows 上的验证记录见 [RELEASE_NOTES.md](RELEASE_NOTES.md)。测试覆盖解析、配置、主题、
查找、服务端协议、终端快照与 fd 传递、背景裁剪/进入动画、扩展清单等；Windows GUI/透明/多窗口/
绑定集成等依赖真实桌面环境，主要靠手动或脚本冒烟验证。开发规范与架构见 [AGENTS.md](AGENTS.md)、
[docs/architecture.md](docs/architecture.md) 与 [docs/SYNC-UPSTREAM-DEV.md](docs/SYNC-UPSTREAM-DEV.md)。

## 彩蛋（元旦快乐 2027）

- 在命令面板（`Ctrl+Shift+K`）输入 `happy-new-year`（或中文 `元旦快乐`）并回车：显示
  “🎉 元旦快乐 2027 · Happy New Year 2027 🎉”与 ASCII 艺术。
- 系统时间处于 2026-12-31 00:00 至 2027-01-03 00:00（UTC+8）期间：
  - 内置欢迎横幅顶部显示 `🎉 元旦快乐 2027 · Happy New Year 2027 🎉`；
  - 启动命令在运行 fastfetch 前额外输出同样的祝福行；
  - 命令面板与多窗口全局概览内显示新年装饰行。
- 彩蛋不改变终端行为，跨平台编译；`happy-new-year` 也列在 `help neko` 输出中。时间窗之外只能
  通过该命令触发。详见 [docs/COMMANDS.md](docs/COMMANDS.md)。

## 已知限制

- **wasm32 网页版已编译（web/rsko.js + web/rsko_bg.wasm）但未在真实浏览器中做运行时验证**；
  源码、web 文件与构建步骤已提供。原生扩展（ABI v2）与 WASM 沙箱扩展是两套机制：浏览器关闭
  原生扩展钩子；浏览器版不支持 PNG Kitty Graphics（f=100），仅原始 RGB/RGBA。
- **Windows 多窗口**（`--server` / `--client`、全局概览、跨窗口拖拽、Panel 跨窗口切换）只在
  Windows 上启用；Unix 仍走上游的独立窗口/fork server 与 Unix socket 标签页转移（SCM_RIGHTS）。
- 多窗口模式存在时概览使用 Neko 全局卡片视图（覆盖所有窗口标签），而不是上游 3D 立方体/堆叠卡片；
  只打开一个窗口时仍使用上游概览。全局概览对远端窗口标签只显示标题/路径，不显示实时预览。
- Windows 官方“默认终端”（Console Handoff）与官方“在终端中打开”动词未实现/未拦截（见
  [docs/WINDOWS-DEFAULT-TERMINAL.md](docs/WINDOWS-DEFAULT-TERMINAL.md)、
  [docs/INTERCEPTION.md](docs/INTERCEPTION.md)）。
- Kitty Graphics 不支持文件/共享内存（`t=f/s`）、动画与完整 placements 管理；Windows 侧信道需用
  `tools/neko-kitty.py` / 命名管道；APC 直发在 ConPTY 下会被剥离（Linux 正常）。
- 不支持分屏与会话保存；Sixel 之外的图片由 Kitty 协议与内置解码覆盖；Unix 跨窗口拖拽依赖同一
  用户/机器的 Unix socket 与 `SCM_RIGHTS`。
- 不支持 BiDi/RTL 重排；查找为逐行匹配；OSC 133 提示符跳转/范围筛选需要 shell 发出 A/B/C/D 标记。
- 少数冷门 DEC/ANSI 扩展未实现（SGR 51/52、字体选择、比例间距、双宽/双高行、DEC 矩形操作、
  选择性擦除、DRCS，以及独立 modifyOtherKeys 2048 路径）。
- Linux 剪贴板依赖 `wl-copy`/`wl-paste`（回退 `xclip`/`xsel`）；备用屏没有回滚历史。
- Neko 0.2 的旧 cat 图标资源已移除；原生扩展 Windows 动态库端到端加载未在本次发布环境实测。

## 许可证

- Neko 原创部分：Copyright (c) 2026 Curtain，MPL-2.0（见 [LICENSE](LICENSE)）。
- 上游 rsko：https://github.com/mifongjvav/rsko ，Copyright (c) 2026 mifongjvav and contributors，
  MPL-2.0；原始许可证保留在 `licenses/LICENSE-rsko`。修改说明见 [NOTICE](NOTICE)。
- 图标由项目作者提供（Neko icon pack：`assets/icon.svg`、`assets/icon.ico`、`assets/wordmark*` 等）。
- 第三方组件：fastfetch 2.73.1（MIT）与 Lua 5.5（MIT）；JetBrainsMono Nerd Font、Noto Sans Mono
  CJK SC、Fira Code（SIL OFL 1.1）；glslangValidator（BSD-3-Clause）；One Half Dark / Kitty 配色（MIT）；
  完整 Rust crate 清单与许可证见 [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md)。
- 行为、配置命名与协议设计参考 kitty、foot、neovide；代码为 Rust 实现。
