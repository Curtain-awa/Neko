# 快捷键

[中文](keybindings.md) | [English](en/keybindings.md)

应用级快捷键可在 `rsko.toml` 的 `[keybindings]` 中重映射：每个动作可写单个按键字符串或字符串数组，`""`/`[]` 禁用；重复绑定、未知修饰键或键名会在配置校验时报错，右键菜单里的快捷键提示也会同步更新。

支持两种风格：

- **Linux 风格**（`style = "linux"`，默认）：`Ctrl+C` 始终作为终端中断，复制使用 `copy` 绑定（默认 `Ctrl+Shift+C` / `Ctrl+Shift+Insert` / `Ctrl+Insert`）。
- **Windows 风格**（`style = "windows"`）：选中文本时 `Ctrl+C` 复制选区并消费按键；没有选区时不拦截，正常发送给终端作为中断。

Neko 0.3.5 默认值：`new_tab = "Ctrl+Shift+T"`、`close_tab = "Ctrl+Shift+W"`、`next_tab = ["Ctrl+Tab", "Ctrl+Shift+Right"]`、`prev_tab = ["Ctrl+Shift+Tab", "Ctrl+Shift+Left"]`。`panel = "Ctrl+Shift+P"`（Panel / SSH）、`command = "Ctrl+Shift+K"`（命令面板）。`overview` 默认 `["Ctrl+Shift+H", "Ctrl+Shift+O"]`，并接受 Neko 0.2 的 `cube` 作为别名；`copy_alt` / `copy_alt2` 兼容字段会并入 `copy`。因为 `Ctrl+Shift+P` 已用于 Panel，上游的 `copy_path` 默认改为 `Ctrl+Shift+Alt+P`（右键菜单仍提供“复制路径/链接”）。

| 默认快捷键 | 功能 |
| --- | --- |
| `Ctrl+Shift+F`（可改） | 打开/关闭查找栏 |
| `Ctrl+滚轮` | 放大/缩小字体（6–72pt） |
| `Enter` / `Shift+Enter`（查找栏内） | 下一个/上一个匹配 |
| `Ctrl+Shift+H` / `Ctrl+Shift+O`（可改 `overview`/`cube`） | 打开/关闭概览（默认堆叠卡片，可按 `S` 切换立方体）；多窗口时为 Neko 全局概览 |
| `Ctrl+Shift+P`（可改 `panel`） | 打开/关闭 Panel / SSH 会话管理器 |
| `Ctrl+Shift+K`（可改 `command`） | 打开/关闭命令面板（Tab 补全） |
| `Ctrl+Shift+T` / `Ctrl+Shift+W`（可改 `new_tab`/`close_tab`） | 新建标签 / 关闭当前标签 |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`（可改 `next_tab`/`prev_tab`） | 下一个/上一个标签（也保留 `Ctrl+Shift+←/→` 旋转切换） |
| `Ctrl+Shift+←` / `Ctrl+Shift+→` | 直接旋转切换到上一个/下一个标签页（默认也绑定为 prev/next_tab） |
| `Ctrl+Shift+C` / `Ctrl+Shift+Insert` / `Ctrl+Insert`（Windows 风格额外支持有选区时 `Ctrl+C`） | 复制选区 |
| `Ctrl+Shift+V`（可改） | 粘贴（遵循括号粘贴模式） |
| `Ctrl+Shift+A`（可改） | 全选当前屏幕 |
| 鼠标中键 | 粘贴 primary 选区 |
| 鼠标右键 / `Shift+F10` / `ContextMenu`（可改） | 打开上下文菜单 |
| `Ctrl+单击` 链接/路径 | 打开链接或路径 |
| `Ctrl+Shift+U`（可改 `open_link`） | 打开鼠标处/终端光标处的 URL 或本地路径 |
| `Ctrl+Shift+Alt+P`（可改 `copy_path`） | 复制鼠标/光标下的路径或链接（无链接时复制光标下的词） |
| `Ctrl+Shift+X`（可改 `copy_output`） | 复制当前/上一条 OSC 133 命令输出 |
| `Shift+PageUp` / `Shift+PageDown`（可改） | 向上/向下翻页历史 |
| `Ctrl+Shift+Home` / `Ctrl+Shift+End`（可改） | 跳到历史最顶端/回到实时底部 |
| `Ctrl+Shift+↑` / `Ctrl+Shift+↓`（可改） | 跳到上一个/下一个 OSC 133 提示符标记 |
| `Ctrl+Shift+PageUp` / `Ctrl+Shift+PageDown`（可改） | 跳到上一个/下一个 OSC 133 命令块（优先输出起点 C） |

## 覆盖层键盘

- **命令面板**：可输入字符，`Tab` 补全/循环候选，`Enter` 执行，`Esc` 关闭，`Backspace` 删除。命令列表见 [COMMANDS.md](COMMANDS.md)。
- **Panel / SSH**：`↑`/`↓` 选择，`Enter` 切换标签或连接 SSH，`N` 新建标签，`X` 关闭选中标签，`Esc`/`Q` 返回；再按 `panel` 快捷键也可关闭。
- **概览（上游）**：方向键/滚轮选择，`Enter` 切换，`N` 新建，`X` 关闭，`S` 切换堆叠/立方体，`Esc` 返回。
- **Neko 全局概览（多窗口）**：`←→↑↓` 选择，`Enter` 切换（跨窗口会激活对应窗口），`N` 新建，`X` 关闭，`Esc` 返回；鼠标点击/拖拽卡片开始跨窗口移动，拖到另一窗口即移动标签，拖到窗口外则撕出新窗口（仅当来源窗口有多个标签时；单标签窗口拖出只会聚焦原窗口）。
- **扩展钩子**：扩展的 `on_key` 在 Neko 覆盖层之前获得按键；若扩展消费了按键，则覆盖层不会收到。详见 [extensions.md](extensions.md)。
