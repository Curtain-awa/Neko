# 设为 Windows 默认终端（Console Handoff）调研记录

## 结论
本版本**没有**写入“默认终端”注册表或注册 COM 服务器：仅设置注册表会让 conhost 把控制台会话交给未实现握手协议的进程，导致 cmd/powershell 无法正常打开。

## 已查到的真实接口（microsoft/terminal CConsoleHandoff.h 与 IConsoleHandoff.h）
- CLSID（Windows Terminal Release）：`2EACA947-7F5F-4CFA-BA87-8F7FBEEFBE69`。
- 接口 `IConsoleHandoff : IUnknown`，IID `E686C757-9A35-4A1C-B3CE-0BCC8B5C69F4`。
- 方法：`HRESULT EstablishHandoff(HANDLE server, HANDLE inputEvent, PCCONSOLE_PORTABLE_ATTACH_MSG msg, HANDLE signalPipe, HANDLE inboxProcess, HANDLE* process)`，另需实现 `IDefaultTerminalMarker`。
- 注册位置：`HKCU\Console\%%Startup` 的 `DelegationConsole` / `DelegationTerminal` 指向 LocalServer32 COM 服务器。

## 为什么尚未实现
收到握手后必须作为 condrv 控制台客户端，通过 `server` 端口完成 portable attach 消息交换（`CONSOLE_PORTABLE_ATTACH_MSG`、`NtConsoleAttach`/`NtRequestWaitReplyPort` 等 NT 内部协议），并接管输入事件、信号管道与输出；这与 Neko 现有 ConPTY(portable-pty) 宿主模型完全不同，需要单独实现一整套 condrv 客户端与生命周期。

## 状态
默认终端：**未实现**。下一步需要按 corehost/OpenConsole 的做法实现 NtConsoleAttach 握手后再提供 `--register-default-terminal`，在此之前不修改注册表。


## corehost 参考源码核查（2026-12-30，已下载到 G:\neko-build\refs\corehost）

- `chconfig/default_registration.hpp` 写入 `HKCU\Console\%%Startup` 的 `DelegationConsole` / `DelegationTerminal` 前会先调用 `GetCurrentPackageFullName`；**没有 MSIX 包身份**时直接拒绝（`notification::send_not_packaged()`）。因此单个未打包 exe 连“设为默认终端”的正规注册路径都走不通。
- 对被委托终端的要求：实现 COM LocalServer 的 `IConsoleHandoff::EstablishHandoff`（及 `IDefaultTerminalMarker`），接收 condrv server 句柄与 `CONSOLE_PORTABLE_ATTACH_MSG`，随后必须有一个 **condrv 控制台宿主** 来接管该会话。参考实现中这包含 `libcoreio/condrv_io.hpp`（529 行）、`condrv_server_source.hpp`、`condrv_objects.hpp`、`console_server_msg.hpp`、`corehost/comserver/comserver_handoff.hpp` 等，是一个完整的 console host。
- Neko 目前把所有会话建立在 ConPTY（portable-pty）上，没有 condrv 宿主；要支持握手只能把整套 condrv 宿主嵌入 exe（大量 NT 内部协议）或额外打包 OpenConsole.exe 等外部 host。

### 结论
在“只允许一个 exe”的约束下，**不做** Windows 默认终端集成；不写注册表、不注册半成品 COM 服务器。参考源码只保留在 G 盘供以后评估。
