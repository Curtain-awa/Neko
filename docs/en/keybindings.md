# Keybindings

[中文](../keybindings.md) | English

Application shortcuts can be remapped under `[keybindings]` in `rsko.toml`: each action accepts a single key string or an array of strings, and `""`/`[]` disables it. Duplicate bindings, unknown modifiers, or invalid key names fail config validation, and shortcut hints in the context menu follow the configured bindings.

Two styles are supported:

- **Linux style** (`style = "linux"`, default): `Ctrl+C` always sends a terminal interrupt; copying uses the `copy` bindings (default `Ctrl+Shift+C` / `Ctrl+Shift+Insert` / `Ctrl+Insert`).
- **Windows style** (`style = "windows"`): `Ctrl+C` copies the selection and consumes the key when text is selected; with no selection it passes through to the terminal as an interrupt.

Neko 0.3.5 defaults: `new_tab = "Ctrl+Shift+T"`, `close_tab = "Ctrl+Shift+W"`, `next_tab = ["Ctrl+Tab", "Ctrl+Shift+Right"]`, `prev_tab = ["Ctrl+Shift+Tab", "Ctrl+Shift+Left"]`. `panel = "Ctrl+Shift+P"` (Panel / SSH), `command = "Ctrl+Shift+K"` (command palette). `overview` defaults to `["Ctrl+Shift+H", "Ctrl+Shift+O"]` and accepts Neko 0.2's `cube` as an alias; legacy `copy_alt` / `copy_alt2` fold into `copy`. Since `Ctrl+Shift+P` now opens the Panel, upstream's `copy_path` moved to `Ctrl+Shift+Alt+P` (the context menu still offers "Copy path/link").

| Default shortcut | Action |
| --- | --- |
| `Ctrl+Shift+F` (configurable) | Open/close the find bar |
| `Ctrl+wheel` | Increase/decrease font size (6–72pt) |
| `Enter` / `Shift+Enter` (in find bar) | Next/previous match |
| `Ctrl+Shift+H` / `Ctrl+Shift+O` (`overview`/`cube`) | Open/close overview (stacked cards by default; `S` switches to cube); Neko global overview with multiple windows |
| `Ctrl+Shift+P` (`panel`) | Open/close the Panel / SSH manager |
| `Ctrl+Shift+K` (`command`) | Open/close the command palette (Tab completion) |
| `Ctrl+Shift+T` / `Ctrl+Shift+W` (`new_tab`/`close_tab`) | New tab / close current tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` (`next_tab`/`prev_tab`) | Next/previous tab (the `Ctrl+Shift+←/→` rotate shortcuts remain bound) |
| `Ctrl+Shift+←` / `Ctrl+Shift+→` | Rotate directly to the previous/next tab |
| `Ctrl+Shift+C` / `Ctrl+Shift+Insert` / `Ctrl+Insert` (Windows style also supports `Ctrl+C` with a selection) | Copy selection |
| `Ctrl+Shift+V` (configurable) | Paste (honors bracketed paste mode) |
| `Ctrl+Shift+A` (configurable) | Select the current screen |
| Middle mouse button | Paste primary selection |
| Right mouse button / `Shift+F10` / `ContextMenu` (configurable) | Open context menu |
| `Ctrl+Click` on a link/path | Open the link or path |
| `Ctrl+Shift+U` (`open_link`, configurable) | Open URL or local path under the mouse or terminal cursor |
| `Ctrl+Shift+Alt+P` (`copy_path`, configurable) | Copy the path/link under the mouse/cursor (or the word under the cursor if no link) |
| `Ctrl+Shift+X` (`copy_output`, configurable) | Copy the current/previous OSC 133 command output |
| `Shift+PageUp` / `Shift+PageDown` (configurable) | Page up/down through scrollback |
| `Ctrl+Shift+Home` / `Ctrl+Shift+End` (configurable) | Jump to scrollback top / return to live bottom |
| `Ctrl+Shift+↑` / `Ctrl+Shift+↓` (configurable) | Jump to the previous/next OSC 133 prompt mark |
| `Ctrl+Shift+PageUp` / `Ctrl+Shift+PageDown` (configurable) | Jump to the previous/next OSC 133 command block (prefers output start C) |

## Overlay keys

- **Command palette**: type characters, `Tab` completes/cycles candidates, `Enter` runs, `Esc` closes, `Backspace` deletes. See [COMMANDS.md](COMMANDS.md) (Chinese; command names are shared).
- **Panel / SSH**: `↑`/`↓` select, `Enter` switches tab or connects SSH, `N` new tab, `X` closes the selected tab, `Esc`/`Q` returns; the `panel` shortcut also closes it.
- **Upstream overview**: arrows/wheel select, `Enter` switches, `N` new tab, `X` closes, `S` toggles stack/cube, `Esc` returns.
- **Neko global overview (multi-window)**: `←→↑↓` select, `Enter` switches (activating the owning window across windows), `N` new tab, `X` closes, `Esc` returns; clicking/dragging a card starts a cross-window move — dropping on another window moves the tab, dropping outside tears off a new window (only when the source window has more than one tab; dragging the only tab out just focuses the source window).
- **Extension hooks**: an extension's `on_key` sees keys before Neko overlays; if it consumes a key, the overlay does not receive it. See [extensions.md](extensions.md).
