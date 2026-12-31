# Neko 命令与首次启动

适用版本：Neko 0.3.5（基于 rsko dev 0.3.5）。

## 命令面板（默认 Ctrl+Shift+K）
在 Neko 内按 `Ctrl+Shift+K` 打开命令面板（键位可在 rsko.toml 的 `[keybindings] command` 自定义）。

- 输入命令后按 `Tab` 补全：只有一个匹配时直接填入；多个候选时反复按 `Tab` 循环切换，并在下方显示候选列表。
- `Enter` 执行，`Esc` 关闭，`Backspace` 删除，输入 `help neko` 显示全部命令。

| 命令 | 说明 |
| --- | --- |
| `help neko` | 显示全部 Neko 自定义命令与说明 |
| `setting neko` | 将 Neko 设为默认终端：启用 Windows 拦截集成（App Paths 拦截 ShellExecute/Win+R 的 cmd、AutoRun 拦截无参数交互式 cmd、文件夹/磁盘右键与经典第一层右键“在 Neko 中打开”） |
| `setting neko off` | 关闭拦截集成，恢复原 AutoRun，并移除相关 HKCU 项 |
| `new-tab` | 在当前窗口新建标签 |
| `new-window` | 通过常驻 server 新建一个 Neko 窗口（Windows 多窗口） |
| `close-tab` | 关闭当前标签（最后一个标签则关闭窗口） |
| `happy-new-year` | 元旦快乐 2027 彩蛋：在面板内显示新年祝福与 ASCII 艺术（也可输入中文 `元旦快乐`） |

`setting neko` / `setting neko off` 只写入 HKCU（当前用户），不需要管理员；经典右键菜单/资源管理器改动在重新打开资源管理器窗口或重启 explorer 后完全生效。非 Windows 平台执行这两个命令会提示失败/仅支持 Windows。

## 元旦快乐 2027 彩蛋
- 命令面板输入 `happy-new-year`（或 `元旦快乐`）回车：显示 “🎉 元旦快乐 2027 · Happy New Year 2027 🎉” 与 ASCII 艺术。
- 日期处于 2026-12-31 00:00 至 2027-01-03 00:00（UTC+8）期间时：
  - 内置欢迎横幅顶部显示 `🎉 元旦快乐 2027 · Happy New Year 2027 🎉`；
  - 启动命令在运行 fastfetch 前额外输出同样的新年祝福行；
  - 命令面板 / 全局概览内也会显示新年装饰行。
- 彩蛋不改变任何终端行为，跨平台编译；时间窗之外只通过 `happy-new-year` 命令触发。

## Panel / SSH 会话管理器（默认 Ctrl+Shift+P）
- 列出所有窗口的全部标签（`●` 本窗口 / `○` 其他窗口）以及 `[[ssh.profiles]]` 中的 SSH 配置。
- `↑`/`↓` 选择，`Enter` 切换到该标签（跨窗口时请求对应窗口激活）或打开新 SSH 标签，`N` 新建标签，`X` 关闭选中标签，`Esc` 返回。
- SSH 配置示例（rsko.toml）：

```toml
[[ssh.profiles]]
name = "我的服务器"
host = "example.com"
user = "curtain"
port = 22
identity = "C:/Users/you/.ssh/id_ed25519"
```

打开 SSH 标签会执行 `ssh [-p PORT] [-i IDENTITY] user@host`（使用系统 PATH 中的 ssh）。

## 首次启动提示
首次正常启动 Neko 时会弹出一次询问：“是否将 Neko 设为默认终端？”

- 选“是”：自动执行与 `setting neko` 相同的拦截集成安装，并重启资源管理器使经典菜单生效。
- 选“否”：不会做任何修改，之后不再询问（记录在 `HKCU\Software\Neko\FirstRunDone = 1`）。
- 想重新体验首次询问：删除 `HKCU\Software\Neko\FirstRunDone`，或使用 `neko.exe --install-integration` 手动启用。
- 自动化/测试可设环境变量 `NEKO_NO_UI=1` 跳过弹窗与资源管理器重启。
- 仅当 Neko 作为常驻 server 首次启动（裸启动且没有已运行的 server）时询问；`--client` / `--tab` 不会询问。

## 命令行集成开关与多窗口
- `neko.exe --install-integration`：启用拦截集成（HKCU），并弹出结果提示。
- `neko.exe --uninstall-integration`：关闭并恢复（含 AutoRun 备份/串联恢复），并弹出结果提示。
- `neko.exe --server`：常驻多窗口服务端（命名管道 `\\.\pipe\neko-server`）。
- `neko.exe --client` / `--client --tab`：请求已运行 server 开窗口 / 标签，然后退出。
- 普通裸启动（无参数）在 Windows 上：若已有 server 则请求新窗口后退出，否则自身成为 server 并打开第一个窗口。
- `neko.exe /c ...`、`neko.exe /k ...`：兼容 App Paths 拦截，等价于 `neko.exe -e cmd.exe /c ...`。

## 其他 Neko 键位（默认值，均可在 [keybindings] 修改）
| 动作 | 默认键 |
| --- | --- |
| 命令面板 | `Ctrl+Shift+K` |
| Panel / SSH | `Ctrl+Shift+P` |
| 概览 / 立方体 | `Ctrl+Shift+H`、`Ctrl+Shift+O` |
| 新建 / 关闭标签 | `Ctrl+Shift+T` / `Ctrl+Shift+W` |
| 下一个 / 上一个标签 | `Ctrl+Tab` / `Ctrl+Shift+Tab`（同时保留 `Ctrl+Shift+←/→`） |
| 复制选区 | `Ctrl+Shift+C`、`Ctrl+Shift+Insert`、`Ctrl+Insert` |
| 复制路径/链接 | `Ctrl+Shift+Alt+P`（`Ctrl+Shift+P` 已用于 Panel） |

旧版 Neko 0.2 的 `cube`、`copy_alt`、`copy_alt2` 字段仍可读取：`cube` 是 `overview` 的别名，`copy_alt*` 会并入 `copy`。
