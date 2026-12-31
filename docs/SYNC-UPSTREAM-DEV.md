# 上游 dev v0.3.5 同步状态（Neko 0.3.5）

Neko 0.3.5 以 **上游 rsko dev 分支 v0.3.5** 为代码基线（`Cargo.toml` 根版本 0.3.5），
在其上移植 Neko 0.2 的专属能力，并保留上游 dev 的全部功能。Neko 0.2 时期采用的 main 分支
文档/资源同步方式已被本版本取代。

## 合并原则
- 代码基线：dev v0.3.5（`src/`、`Cargo.toml`、`Cargo.lock`、`build.rs`、`shaders/`、`assets/`、
  `sdk/`、`examples/`、`include/`、`web/`、`man/`、`tools/`、`docs/`）。
- 上游已有实现优先复用：标签页（`App::tabs`/`inactive_tabs`/State 交换）、概览
  （`src/app/cube.rs` 的 stack/3D cube 与动画）、Windows 后台材质（`win_backdrop`）、
  DirectComposition 交换链、键盘协议/查找/链接/扩展/背景/工具/补全/man。
- Neko 0.2 在 main 上有的实现（旧 `Manager`、旧 cube、旧 keybindings、旧 config 等）按 dev 的
  新结构重写或把 Neko 语义（默认值、字段名、行为）移植到 dev 代码里，而不是整文件回退。

## 功能对照（dev 功能 → 本版本状态）

| 上游 dev 0.3.5 功能 | 状态 | 说明 |
| --- | --- | --- |
| 原生扩展 ABI v2（`src/extensions/*`、SDK、`include/rsko_ext.h`、examples） | 保留 | 源码、workspace 成员与文档完整；随包提供可构建的 SDK/examples 源码 |
| WASM 沙箱扩展（`extensions_wasm.rs`） | 保留源码 | 浏览器后端的空实现；浏览器不加载原生扩展 |
| WebGPU / wasm32 浏览器构建（`*_wasm.rs`、`web/`、wasm 依赖） | 保留并已构建 | 安装 Rust 1.99.1 wasm32-unknown-unknown 标准库 + wasm-bindgen-cli 0.2.131 后成功构建 `web/rsko.js` + `web/rsko_bg.wasm`；未在真实浏览器中运行时验证 |
| 图片 / GLSL / 视频背景（`app/background.rs`、额外 shader） | 保留 | 配置模板与文档已同步 |
| `rsko-cli`（Sixel/Shader/ANSI test/WM） | 保留 | 随 Cargo workspace 构建 `rsko-cli.exe` |
| man 手册、bash/fish/zsh 补全、桌面条目 | 保留 | `man/`、`tools/`、`assets/rsko.desktop` |
| 链接、正则查找、动画（Neovide 光标/淡入/粒子/帧节奏） | 保留 | 未改动 |
| 服务端 / 标签页转移（Unix socket、SCM_RIGHTS、`--import-tab`） | 保留（Unix） | Windows 上由 Neko 命名管道多窗口方案替代（见下） |
| 堆叠卡片 / 3D 立方体概览、FXAA/TAA、工作区徽标、旋转切页 | 保留 | 单窗口时始终使用；多窗口打开时改用 Neko 全局卡片概览 |
| `[keybindings]` 可配置快捷键 | 保留并扩展 | 新增 `panel`、`command`；`overview` 支持 Neko 0.2 的 `cube` 别名；`copy_alt*` 兼容字段 |
| docs（含英文）、ANSI/终端协议、Windows DirectComposition/Acrylic 等 | 保留 | 文档在 dev 基础上补充 Neko 内容 |
| `build.rs` PE 图标 / `rsko.rc` | 保留 | 图标已替换为 Neko 新图标（多帧 `assets/icon.ico`） |

## Neko 专属实现（相对上游 dev 的改动）

| Neko 功能 | 实现位置 | 备注 |
| --- | --- | --- |
| 品牌：窗口标题默认 "Neko"、文档中文优先、图标包 | `config.rs`、`README*`、`assets/`、`web/`、`docs/` | 桌面条目 app-id/图标名仍为 `rsko` |
| 内置字体（JetBrainsMono Nerd Font x4、Noto CJK、Fira Code x2） | `src/font.rs`、`assets/fonts/`、`licenses/OFL-*` | 编译进 exe；加载顺序：配置 family → 内置 → 系统回退 |
| fastfetch 启动屏 + 内置欢迎横幅 | `src/welcome.rs`、`fastfetch/`、`App::finish_init`/`flush_welcome` | Windows 用 cmd `/S /K` 运行；无 fastfetch 时内置横幅 |
| Kitty 主题 + 7 个预设 | `src/theme.rs`、`ColorsConfig::theme` | 默认 Kitty；显式字段覆盖 |
| 可自定义快捷键 | `src/keybindings.rs`、`src/config.rs` | 见 `docs/COMMANDS.md` |
| Panel / SSH 会话管理器 | `src/app/neko.rs`、`App::handle_neko_overlay_key`、`panel_entries` | 默认 Ctrl+Shift+P；列出所有窗口标签（全局 registry）与 SSH profile |
| 命令面板 + 元旦快乐彩蛋 | `src/app/neko.rs`、`CUSTOM_COMMANDS`/`new_year_*` | 命令见 `docs/COMMANDS.md` |
| 首次启动提示 / 拦截集成 / `--install-integration` | `src/main.rs`（`apply_integration` 等） | HKCU only；`NEKO_INSIDE=1` |
| Windows 多窗口 server/client | `src/main.rs`、`src/platform.rs`（命名管道）、`src/app/manager.rs` | `--server`/`--client`/`--client --tab`；裸启动自动成为 server |
| 全局概览（多窗口标签聚合、跨窗口切换/关闭/拖拽/撕出） | `src/app/neko.rs`、`src/app/manager.rs`、`State::neko_cube*` | 多窗口时才启用；单窗口保留上游 stack/cube |
| Kitty Graphics Protocol + PNG 解码器 + 侧信道 | `src/term/parser.rs`（APC 提取）、`src/term/mod.rs`（`handle_kitty_apc`）、`src/term/images.rs`（`kitty_place`）、`src/png.rs`、`src/platform.rs`、`tools/neko-kitty.py` | 支持 f=24/32/100、分块、查询、删除 |
| SIMD 辅助 | `src/simd.rs` | SSE2/SSSE3 + 标量回退 |
| Windows 默认 shell `cmd.exe` | `src/pty.rs` | 可在 `[shell]` 改 PowerShell/pwsh |
| 默认亚克力/无边框/圆角 | `src/config.rs`、`src/app/mod.rs` | Windows 默认 0.55/acrylic/decorations=false |

## 与上游 dev 不同的已知行为
- **快捷键默认值**：`Ctrl+Shift+P` 归 Neko Panel，上游的 `copy_path` 改为
  `Ctrl+Shift+Alt+P`；`Ctrl+Shift+H` 也归概览（`Ctrl+Shift+O` 仍有效）；`new_tab` /
  `close_tab` 默认为 `Ctrl+Shift+T`/`Ctrl+Shift+W`；`next_tab`/`prev_tab` 增加
  `Ctrl+Tab`/`Ctrl+Shift+Tab`。
- **Windows 多窗口**：上游 Windows 上无 server/client；Neko 的命名管道多窗口与全局概览仅在
  Windows 启用。崩溃/强杀 server 后命名管道实例会被系统回收；残留下一个进程请用任务管理器结束。
- **CWD/标题**：全局 registry 的标题/路径来自各窗口 active State 或后台 `TabSession`；远端
  标签只有标题/路径，没有实时缩略预览。
- **扩展/背景/标签 API**：Neko 新增的 `UserEvent` 变体仅在非 wasm 构建存在；wasm 构建保持上游
  接口。Neko 专属的 manager/neko/panel 代码按 `not(wasm32)` 隔离；`welcome.rs` 与 `simd.rs` 全平台
  编译（wasm 下为标量实现），`term/mod.rs` 的 PNG 解码在 wasm 下通过 `decode_kitty_png` 返回不支持。

## 构建与依赖变更
- `Cargo.toml`：保留 dev 依赖（`regex`、`image`、`libloading`、`serde_json`、`sha2`、
  `web-time`、`windows-sys 0.61`、wasm 依赖等），新增 `libz-sys`（Neko 的 PNG 解码器）与
  `windows 0.58`（Neko `platform.rs` 的 DirectComposition/ANGLE 辅助）。
- 缺失 crate 已按 `Cargo.lock` 校验下载并 vendor（`G:\neko-build\vendor`，构建环境使用）。
  源码打包中不包含 vendor 目录（与上游一致）；离线构建时请先把 `Cargo.lock` 中所有 registry
  crate 放入 vendor 或允许 cargo 访问 crates.io。
- `vendor/portable-pty/` 保留上游的必要 Wine 兼容补丁。

## 未合并/未验证项
- wasm32 已成功编译并生成 `web/rsko.js`（91,628 字节）与 `web/rsko_bg.wasm`（3,985,359 字节），但未在浏览器中运行验证；浏览器版的 PNG Kitty Graphics（f=100）返回不支持，仅原始 RGB/RGBA 可用（`decode_kitty_png` 的 wasm 分支）。Windows 原生构建有效。
- 上游 dev 的 Unix 专属扩展示例 `extension-wayland-wm` 仅随源码提供；Windows 上不构建/不加载
  Wayland 合成器示例（workspace 成员仍保留，Linux 上可按上游文档测试）。
- 没有发现需要放弃的上游 dev 功能；除 wasm 编译产物与上述平台差异外，dev 0.3.5 的能力均在源码中。
