# Neko Beta — P3 / P4 设计草案（foot 式常驻进程 + 跨窗口拖标签）

## 现状（P1/P2 后）
- 一个 `App` 只有一个 `Window` + 一个 `State`（活动标签字段 + 后台 `Vec<TabSession>`）。
- 立方体只列出当前窗口的标签。

## P3：常驻进程 + 多窗口

### 进程与入口
- `neko --server`：常驻服务端，独占事件循环；可打开和管理任意数量的窗口。
- `neko --client [new-window|new-tab] [--cwd DIR] [--cmd ...]`：默认作为客户端，通过命名管道
  `\\.\pipe\neko-server-v1` 发送请求；若 server 不存在则自行启动（带子进程 detach）。
- 无参数启动保持兼容：先尝试作为 client 请求默认窗口，失败则作为 server。

### 核心结构（server 进程内）
    struct WindowManager {
        windows: Vec<WindowSlot>,   // 顺序即窗口 id 顺序
        next_window_id: u64,
        snapshot_cache: HashMap<(u64 /*win*/, u64 /*tab*/), Snapshot>,
    }
    struct WindowSlot {
        id: u64,
        window: Arc<winit::window::Window>,
        state: State,               // 现有 State，一个窗口一份
    }
- 事件循环从 `App` 拆成 `ServerApp`：按 `window_id()` 把事件路由到对应 `WindowSlot`。
- 字体/着色器/字形图集可后续提升为 server 级共享（进一步加快新窗口启动）；
  第一步先每窗口一份 Renderer，确保正确性。

### 命名管道协议（长度前缀 JSON，UTF-8 或二进制）
请求：
- `new-window { cwd?, command?, tab? }` → 返回 window_id
- `new-tab { window_id?, cwd? }` → 返回 (window_id, tab_id)
- `list` → 所有窗口与标签元数据（id, title, cwd）
- `focus { window_id }`
- `close-tab { window_id, tab_id }`
- `move-tab { from_window, tab_id, to_window, position }`（P4）
事件（server → client，可选）：
- `tab-added` / `tab-closed` / `window-closed`

### 立方体汇总所有窗口
- 立方体打开时列出 `windows` 中所有标签（跨窗口），按窗口分组或全局编号。
- 每窗口在切换/打开立方体时把活动快照上传到 `snapshot_cache`（必要时 CPU readback 成 Rgba8，
  或改为 server 级共享 GPU 纹理），立方体选中的标签若属于其他窗口则请求该窗口激活并聚焦。
- 新开的独立窗口注册到同一 server 后，其标签自然出现在任何窗口的立方体里（满足“新窗口自动出现在立方体”）。

## P4：跨窗口拖标签 + 动画
- 标签按下并移动超过阈值进入拖拽：源窗口发送 `drag-start { window, tab }`；
  server 广播 `drag-over { target_window }`，目标窗口高亮放置区。
- 鼠标移动转成相对屏幕坐标；winit 跨窗口鼠标事件：自建协议（server 轮询/全局鼠标钩子）
  或用 OLE 拖放（跨进程时）；同 server 内优先自建坐标协议。
- 松开：命中其他窗口 → `move-tab`；松开在所有窗口外 → `tear-off` 新建窗口并迁移标签。
  TabSession 迁移保留 Terminal/PTY/scrollback（PTY 不变，仅渲染归属变化）。
- 动画：拖动时半透明缩略图跟随光标，放下/弹回用现有弹簧；新窗口淡入。

## 实施顺序
1. ServerApp 多窗口壳（先把现有单窗口逻辑搬进 WindowSlot，验证能开两个窗口）。
2. 管道协议 + `--server`/`--client`（new-window/new-tab/list/focus）。
3. 跨窗口标签汇总进立方体（快照缓存 + 切换/聚焦）。
4. 同 server 拖拽（自建协议）→ 拖出新建窗口 → 动画打磨。

## 风险
- winit 单 EventLoop 多窗口需要所有 `window_event` 路由从 `self.window/self.state` 改为按窗口 id。
- 快照跨窗口共享涉及 GPU 资源归属，先 CPU readback 保证可行，再优化。
- Windows 默认终端（Console Handoff COM）和跨进程拖拽属于后续独立阶段。

## 实现状态（已落地）
- P3：`Manager` 持有多个 `App`（各自窗口 + State），`--server`/`--client`、命名管道 `\\\\.\\pipe\\neko-server`、new-window/new-tab、跨窗口 `CubeEntry` 注册表、立方体远程切换/关闭/聚焦已实现并实测（单进程 3 窗口、4 标签汇总）。
- P4：立方体 HUD 标签胶囊拖拽、Manager 全局光标/左键轮询、目标窗口高亮、半透明标签卡片、弹簧动画、`State::take_tab/adopt_tab` 迁移 Terminal/PTY/回滚、拖出新建窗口（单标签源窗口改为置前）已实现；跨窗口像素缩略图与 OLE 跨进程拖拽未做。
- 默认键位：cube = Ctrl+Shift+H，copy = Ctrl+Shift+C（copy_alt = Ctrl+Shift+Insert，copy_alt2 = Ctrl+Insert），全部可在 `[keybindings]` 自定义。
