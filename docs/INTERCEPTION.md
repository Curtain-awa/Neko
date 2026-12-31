# 命令拦截方案说明

## 已实现（用户级、可撤销）
- **App Paths**：`HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\cmd.exe` -> neko.exe
  - ShellExecute / Win+R / 地址栏输入 `cmd` 时启动 neko.exe，`/c`、`/k` 参数自动转为在 Neko 内运行 cmd。
- **AutoRun 拦截**：`HKCU\Software\Microsoft\Command Processor\AutoRun` -> `call "<exe目录>\neko-autorun.cmd"`
  - 开始菜单/快捷方式直接启动的无参数 cmd（`CMDCMDLINE` 去掉引号与空格后等于 `ComSpec`）会打开 Neko 后退出原 cmd；
  - 原有 AutoRun 值备份在 `HKCU\Software\Neko\PrevAutoRun` 并串联执行，卸载恢复；
  - Neko 在 PTY 中设置 `NEKO_INSIDE=1`，wrapper 遇到该变量立即跳过；
  - `cmd /c ...`、`cmd /k ...` 带参数调用不拦截。
- **右键菜单**：`Directory\shell\OpenInNeko`、`Directory\Background\shell\OpenInNeko`、`Drive\shell\OpenInNeko` -> `neko.exe -C "%V"`。
- **经典右键菜单**：`HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32` 空值 → Win11 右键第一层直接显示经典菜单（含“在 Neko 中打开”）；需重启 explorer。卸载时若该键由安装新增则删除。
- 卸载：`neko.exe --uninstall-integration`（恢复 AutoRun、删除 App Paths/菜单/经典菜单键）。

## 为什么不能拦截 Windows 11 官方“在终端中打开”
- Windows Terminal 的 AppxManifest 通过 `desktop4:FileExplorerContextMenus` 注册动词 `OpenTerminalHere`，CLSID `9f156763-7844-4dc4-b2b1-901f640f5155`，实现是包内 `WindowsTerminalShellExt.dll`。
- 其源码 `OpenTerminalHere.cpp` 的 `Invoke`：取 DLL 所在模块目录，替换文件名为 `WindowsTerminal.exe`，然后直接 `CreateProcessW("<包目录>\WindowsTerminal.exe -d <目录>") `。不经过 ShellExecute、App Paths、PATH 或 wt.exe 别名。
- 可强制拦截的办法只有在 HKLM 写 IFEO 劫持 `WindowsTerminal.exe`（需管理员，会替换全部 Windows Terminal 启动）或替换受签名保护的包内 DLL——都高风险且破坏其他功能，因此未做。
- 采用方案：通过经典菜单键让“在 Neko 中打开”直接出现在第一层右键菜单；官方“在终端中打开”是否同时显示取决于 Explorer 的经典菜单呈现。

## 其他限制
- 系统官方“默认终端”（Console Handoff）需 condrv 宿主 + MSIX 身份，未实现（见 WINDOWS-DEFAULT-TERMINAL.md）。
- 程序内部 `CreateProcess("cmd.exe /c ...")`、双击 `.bat/.cmd` 不拦截。
