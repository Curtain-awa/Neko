# Neko (rsko 0.3.5)

<p align="center">
  <img src="assets/icon.svg" width="112" alt="Neko icon">
  <br>
  <img src="assets/wordmark.png" width="360" alt="Neko">
</p>

[中文](README.md) | English

[![License](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.3.5-informational.svg)](Cargo.toml)
![Rust](https://img.shields.io/badge/rust-1.88%2B-orange.svg)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20WebGPU-lightgrey.svg)

Neko is a Windows-first fork of [rsko](https://github.com/mifongjvav/rsko). Version **0.3.5** is based on
**upstream dev v0.3.5** and ports every Neko 0.2-specific capability on top of it: branding, embedded
fonts, the fastfetch startup screen, Kitty theme presets, Panel/SSH manager, command palette, default
terminal interception on Windows, Windows multi-window server/client, and Kitty Graphics Protocol.
Under the hood it is a Rust + wgpu GPU-accelerated terminal: multi-tab single window, stacked-card /
3D-cube overview, unlimited scrollback, regex find, Sixel images, in-terminal GLSL shaders, image/GLSL/
video backgrounds, native dynamic-library extensions (ABI v2), and WASM sandbox extension stubs.

> Licensed under MPL-2.0. Modifications and attribution are in [NOTICE](NOTICE) and
> [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Features

### Everything from upstream dev 0.3.5

- **GPU rendering**: wgpu linear-light HDR (DX12 on Windows, Vulkan/GLES on Linux, WebGPU sources);
  FreeType, rustybuzz ligatures, Nerd Font/CJK/Emoji fallback; procedural block/box glyphs; Sixel;
  Windows DirectComposition transparent swapchain and DWM Mica/Mica Alt/Acrylic.
- **Terminal**: common VT/ANSI, true color, alt screen, bracketed paste, synchronized output 2026,
  Kitty keyboard protocol, mouse reporting, wide/combining characters, DECSCUSR, focus/pixel/color
  queries, OSC 52/8/7/133.
- **Find and links**: `Ctrl+Shift+F` incremental find (regex, case, whole word, OSC 133 command-block
  scope); hover-underlined URLs/local paths opened with Ctrl+click or `open_link`; copy path and
  command output.
- **Tabs and overview**: `Ctrl+Shift+O` (and Neko's `Ctrl+Shift+H`) opens the overview; stacked
  cards by default, `S` switches to the 3D cube; live previews, tab rotation, FXAA/TAA; on Unix tabs can
  be torn off or moved between rsko windows.
- **Backgrounds and entry motion**: off by default; per-tab image, GLSL, or video (needs `ffmpeg` /
  `ffprobe`) backgrounds with cover/contain/stretch/center/tile, position, offset, scale, opacity, dim,
  blur, and spring zoom/fade on tab entry.
- **Motion**: Neovide-style cursor spring/trail/particles; smooth scrolling; new-text fade; ANSI blink
  fade; fixed-cadence frame pacing.
- **In-terminal GLSL shaders**: `rsko-cli shader` renders fragment shaders in the terminal grid; see
  [docs/custom-shaders.md](docs/custom-shaders.md).
- **Native extensions ABI v2**: dynamic libraries can hot-apply config, intercept input/output, drive
  tabs and draw overlays (including `frame.overlay_images` and `on_mouse_*` hooks). SDK in
  `sdk/rsko-ext`, C header `include/rsko_ext.h`, examples `extension-demo`, `extension-notify`,
  `extension-wayland-wm`; docs [docs/extensions.md](docs/extensions.md).
- **WASM sandbox extensions**: `src/extensions_wasm.rs` provides no-op hooks for the browser/restricted
  backend; native extensions are unavailable under WASM.
- **Tools**: `rsko-cli` (Sixel image output, GLSL shader DCS, ANSI test, nested Wayland WM switch),
  man pages, bash/fish/zsh completions, desktop entry.
- **WebGPU / wasm32 browser build**: `src/*_wasm.rs`, `web/` and wasm dependencies are included with
  build instructions below. This release includes built artifacts `web/rsko.js` + `web/rsko_bg.wasm`
  (wasm32-unknown-unknown + wasm-bindgen 0.2.131), not yet runtime-tested in a real browser (see
  Known limitations).

### Neko-specific features (preserved from 0.2, adapted to 0.3.5)

- **Branding**: default window title `Neko`; Chinese-first docs; new icon pack (deep-navy rounded tile
  + green `$>` + light-gray `Neko |`) used for the PE icon, window/taskbar icon, README and web
  favicon; the desktop entry keeps the `rsko` app-id/icon name for upstream compatibility.
- **Embedded fonts**: JetBrainsMono Nerd Font (4 variants), Noto Sans Mono CJK SC, Fira Code Regular/
  Bold compiled into the binary; configurable fallback list; `[font] family = "Fira Code"` works.
  Licenses in `licenses/OFL-*.txt`.
- **fastfetch startup screen**: bundled fastfetch 2.73.1 + `lua55.dll` + Chinese
  `fastfetch/fastfetch.jsonc` (blue Windows flag, Kitty colors, C: drive only). Normal launches (no
  `-e`) run it with `--pipe false` before the shell prompt; the built-in banner is the fallback.
- **Themes**: Kitty default; `[colors] theme` supports `kitty`, `catppuccin-mocha`, `dracula`,
  `gruvbox-dark`, `nord`, `tokyo-night`, `solarized-dark`; explicit color fields override the preset.
- **Customizable keybindings**: `[keybindings]` for panel/command palette/overview/tabs/copy etc.
  Defaults and compatibility aliases (`cube`, `copy_alt`, `copy_alt2`) are in
  [docs/COMMANDS.md](docs/COMMANDS.md) and [docs/keybindings.md](docs/keybindings.md).
- **Panel / SSH manager** (`Ctrl+Shift+P`): lists tabs from every window and `[[ssh.profiles]]`
  (name/host/user/port/identity); Enter switches or opens an SSH tab, N new tab, X close, Esc back.
- **Command palette** (`Ctrl+Shift+K`): Tab completion with cycling candidates; commands `help neko`,
  `setting neko`, `setting neko off`, `new-tab`, `new-window`, `close-tab`, `happy-new-year`.
  See [docs/COMMANDS.md](docs/COMMANDS.md).
- **Windows first-run prompt and interception integration** (HKCU only): asks once whether to make Neko
  the default terminal (Yes installs the integration and restarts Explorer; No changes nothing; both
  store `HKCU\\Software\\Neko\\FirstRunDone=1`); `--install-integration` /
  `--uninstall-integration`; `NEKO_NO_UI=1` skips dialogs. Integration: App Paths (cmd.exe →
  neko.exe), folder/background/drive "Open in Neko" (`-C "%V"`), Win11 classic first-level context
  menu, AutoRun interception of argument-less cmd (`neko-autorun.cmd`, preserving/chaining the previous
  AutoRun). PTYs set `NEKO_INSIDE=1`. See [docs/INTERCEPTION.md](docs/INTERCEPTION.md). The official
  default-terminal COM/condrv handoff is not implemented (not viable as a single unpackaged exe; see
  [docs/WINDOWS-DEFAULT-TERMINAL.md](docs/WINDOWS-DEFAULT-TERMINAL.md)).
- **Windows multi-window server/client**: one process (`src/app/manager.rs`) owns multiple windows;
  `--server`, `--client`, `--client --tab` talk over the `\\\\.\\pipe\\neko-server` named
  pipe; a bare launch becomes the server when none is running. With multiple windows the overview
  switches to Neko's global card view (all windows' tabs, cross-window switch/close, N/X, drag a card
  to another window or outside to tear off); a single window keeps upstream's stack/cube overview.
- **Kitty Graphics Protocol**: APC extraction + `handle_kitty_apc`, raw RGB/RGBA (`f=24/32`), PNG
  (`f=100` through own `src/png.rs` + `libz-sys`), chunked base64 (`m=1`), query (`a=q` replies
  `OK`) and delete. ConPTY strips APC on Windows, so a `\\\\.\\pipe\\neko-kitty` side channel
  and `tools/neko-kitty.py` (PNG passthrough; Pillow for other formats) are provided.
- **SIMD helpers**: `src/simd.rs` SSE2 ESC search and SSSE3 RGB→RGBA expansion (x86_64 with scalar
  fallbacks), self-tested with the source.
- **Windows default shell**: `cmd.exe` (`%COMSPEC%`) first for fast startup; `[shell]` still accepts
  `program`/`args` (PowerShell etc.). Unix keeps `$SHELL`.
- **Acrylic transparency**: Windows defaults to `opacity = 0.55`, `backdrop = "acrylic"`, borderless
  rounded corners (`decorations = false`), DX12 + DirectComposition; `mica`/`mica_alt` also work.
- **New Year 2027 Easter egg**: palette command `happy-new-year` (or `元旦快乐`) shows a greeting and
  ASCII art; from 2026-12-31 00:00 to 2027-01-03 00:00 (UTC+8) the welcome screen, fastfetch line and
  palette/global overview also show `🎉 元旦快乐 2027 · Happy New Year 2027 🎉`. See
  [docs/COMMANDS.md](docs/COMMANDS.md).

## Quick start

### Build

Rust 1.88+ is required. Linux needs FreeType 2, fontconfig, Wayland client libraries and a Vulkan or
OpenGL ES driver. Windows builds with the GNU toolchain (w64devkit gcc) and bundled FreeType.

```bash
cargo build --release            # current platform
cargo build --release --offline  # Windows (GNU toolchain)
# outputs: target/release/rsko.exe and target/release/rsko-cli.exe
```

The released `neko.exe` was built from this source on Windows 11 for `x86_64-pc-windows-gnu` and is
shipped with `rsko-cli.exe`, `glslangValidator.exe`, `neko-autorun.cmd` and `fastfetch/`.
On Windows, full GLSL compilation uses `glslangValidator.exe` (next to the exe or `RSKO_GLSLANG`),
falling back to naga when missing.

### Windows (experimental)

- Run `neko.exe` directly (GUI subsystem, no console flash). The first normal launch asks once about
  making Neko the default terminal; `NEKO_NO_UI=1` skips dialogs and the Explorer restart.
- Keep the bundled `fastfetch/` directory next to the exe; without it the built-in welcome banner is used.
- `--server` / `--client` / `--client --tab` use the named pipe; kill stale server processes from Task
  Manager if needed. Integration is HKCU-only and removable with `neko.exe --uninstall-integration`.
- Legacy Neko 0.2 keys (`borderless`, `cube`, `copy_alt`, `copy_alt2`) still parse; see `rsko.toml`.

### Browser (WebGPU / wasm32, experimental)

The sources and build scripts are kept: `web/build.sh`, `web/index.html`, `web/serve.py`,
`src/font_wasm.rs`, `src/pty_wasm.rs`, `src/extensions_wasm.rs`.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
./web/build.sh
python3 web/serve.py 8080
```

- `http://localhost:8080/?pty=/ws` connects to a real local shell; `http://localhost:8080/` uses the
  built-in demo shell (`help`). `web/serve.py` imports `fcntl`/`pty` (POSIX-only): on Windows run it
  from WSL/Linux for the real-shell bridge, or serve `web/` with `python -m http.server 8080` for the
  demo shell only (no `/ws` PTY bridge). The page reads `/rsko.toml` (`?config=URL` overrides); config changes
  need a reload.
- Canvas2D fonts; naga GLSL fallback without `glslangValidator`; native extensions, Client/Server,
  cross-window tab drag, and Neko's Panel/command palette/interception are unavailable in the browser.

> **Status**: the wasm32-unknown-unknown standard library and wasm-bindgen-cli 0.2.131 were installed
> in this build environment; `cargo build --target wasm32-unknown-unknown --bin rsko` and wasm-bindgen
> both succeeded, producing `web/rsko.js` (~92 KB) and `web/rsko_bg.wasm` (~4.0 MB). Interactive /
> WebGPU runtime behaviour has not been verified in a real browser yet. PNG Kitty graphics (f=100) are
> unavailable in the browser build (raw RGB/RGBA f=24/32 still work).

## Configuration

The first run creates `$XDG_CONFIG_HOME/rsko/rsko.toml` (Linux, default `~/.config/rsko/rsko.toml`) or
`%APPDATA%\\rsko\\rsko.toml` (Windows). [rsko.toml](rsko.toml) is the annotated default; changes
hot-reload after about 0.4 s (`shell` and transparency switching need a restart). See
[docs/configuration.md](docs/configuration.md), [docs/keybindings.md](docs/keybindings.md),
[docs/COMMANDS.md](docs/COMMANDS.md), [docs/INTERCEPTION.md](docs/INTERCEPTION.md) and
[docs/extensions.md](docs/extensions.md).

## Command line and environment

```text
neko.exe [--config FILE] [-C DIR] [-e COMMAND...]
neko.exe --server [--config FILE] [--client] [--client --tab]
neko.exe --install-integration | --uninstall-integration
rsko [--config FILE] [-C DIR] [-e COMMAND...] [--server] [--socket PATH]   # Unix
rsko-cli <image|shader|ansi-test|wm> ...
```

- `RSKO_GPU_POWER=high|low|auto`, `WGPU_BACKEND` (e.g. `dx12`), `RSKO_GLSLANG`,
  `RUST_LOG=rsko=debug`, `NEKO_NO_UI=1` (skip first-run/integration dialogs).
- Unix auto-starts `rsko --server` in the background; Windows bare launches become the resident server
  (see above). `man ./man/rsko.1` documents the CLI.

## Tests and development

```bash
cargo test --locked
cargo test --locked -p extension-wayland-wm
cargo build --release --locked
./target/release/rsko-cli ansi-test
```

Verification performed for this release is recorded in [RELEASE_NOTES.md](RELEASE_NOTES.md). Tests
cover parsing, config, theme, find, server protocol, terminal snapshots and fd passing, background
crop/entry animation, extension manifests, etc. Windows GUI/transparency/multi-window/integration
paths need a real desktop and were smoke-tested manually/with scripts. Architecture and sync status:
[AGENTS.md](AGENTS.md), [docs/architecture.md](docs/architecture.md),
[docs/SYNC-UPSTREAM-DEV.md](docs/SYNC-UPSTREAM-DEV.md).

## Easter egg (New Year 2027)

- In the command palette (`Ctrl+Shift+K`) run `happy-new-year` (or Chinese `元旦快乐`): shows the
greeting “🎉 元旦快乐 2027 · Happy New Year 2027 🎉” and ASCII art.
- While the system clock is between 2026-12-31 00:00 and 2027-01-03 00:00 (UTC+8): the built-in welcome
banner shows the greeting line at the top, the startup command prints it before running fastfetch, and
the command palette / multi-window global overview show a festive line.
- It never changes terminal behaviour and compiles on every platform; outside the window it is only
reachable through the `happy-new-year` command. See [docs/COMMANDS.md](docs/COMMANDS.md) (Chinese).

## Known limitations

- **The wasm32 web build is compiled (`web/rsko.js` + `web/rsko_bg.wasm`) but not runtime-verified in
  a real browser**; sources, web files and instructions are included. Native extensions (ABI v2) and
  WASM sandbox extensions are separate; the browser disables native extension hooks and does not
  support PNG Kitty graphics (f=100), only raw RGB/RGBA.
- **Windows multi-window** (--server/--client, global overview, cross-window drag, cross-window Panel
  switching) is Windows-only; Unix keeps upstream's per-window/fork server and Unix-socket tab
  transfer (SCM_RIGHTS).
- With multiple windows open, the overview is Neko's global card view (not the upstream 3D cube/stack);
  remote tabs show title/path only, not live previews. Single-window overviews remain upstream's.
- The official Windows default-terminal COM/condrv handoff and the official "Open in Terminal" verb
  are not implemented/intercepted (see [docs/WINDOWS-DEFAULT-TERMINAL.md](docs/WINDOWS-DEFAULT-TERMINAL.md)
  and [docs/INTERCEPTION.md](docs/INTERCEPTION.md)).
- Kitty Graphics: no file/shared-memory transmission (`t=f/s`), animations or full placement
  management; on Windows use `tools/neko-kitty.py` / the named pipe because ConPTY strips APC.
- No split panes or session save; images are Sixel plus Kitty protocol decoders; Unix cross-window drag
  needs the same user/machine Unix socket and `SCM_RIGHTS`.
- No BiDi/RTL reordering; find is line-based; OSC 133 prompt navigation/scope requires shell A/B/C/D
  markers. A few rare DEC/ANSI extensions are unimplemented (SGR 51/52, font selection, proportional
  spacing, double-width/height lines, DEC rectangular ops, selective erase, DRCS, standalone
  modifyOtherKeys 2048).
- Linux clipboard relies on `wl-copy`/`wl-paste` (fallback `xclip`/`xsel`); the alt screen has no
  scrollback. Neko 0.2's old cat icon assets are removed.

## License and credits

- Neko original work: Copyright (c) 2026 Curtain, MPL-2.0 (see [LICENSE](LICENSE)).
- Upstream rsko: https://github.com/mifongjvav/rsko , Copyright (c) 2026 mifongjvav and contributors,
  MPL-2.0; the original license is preserved in `licenses/LICENSE-rsko`. See [NOTICE](NOTICE).
- Icons provided by the project author (Neko icon pack: `assets/icon.svg`, `assets/icon.ico`,
  `assets/wordmark*.svg`, etc.).
- Third-party: fastfetch 2.73.1 (MIT) and Lua 5.5 (MIT); JetBrainsMono Nerd Font, Noto Sans Mono CJK SC
  and Fira Code (SIL OFL 1.1); glslangValidator (BSD-3-Clause); One Half Dark / Kitty palettes (MIT);
  the full Rust crate list and licenses are in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
- Behaviour, config naming and protocols are informed by kitty, foot and neovide.
