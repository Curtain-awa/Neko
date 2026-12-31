//! rsko — a modern GPU-accelerated terminal emulator for Wayland and Windows.
//!
//! SPDX-License-Identifier: MPL-2.0

mod app;
mod config;
#[cfg(target_os = "linux")]
mod desktop;
#[cfg(not(target_arch = "wasm32"))]
mod extensions;
#[cfg(target_arch = "wasm32")]
#[path = "extensions_wasm.rs"]
mod extensions;
#[cfg(not(target_arch = "wasm32"))]
mod font;
#[cfg(target_arch = "wasm32")]
#[path = "font_wasm.rs"]
mod font;
mod keybindings;
#[cfg(not(target_arch = "wasm32"))]
mod platform;
#[cfg(not(target_arch = "wasm32"))]
mod png;
#[cfg(not(target_arch = "wasm32"))]
mod pty;
#[cfg(target_arch = "wasm32")]
#[path = "pty_wasm.rs"]
mod pty;
mod renderer;
mod search;
#[cfg(unix)]
mod server;
mod simd;
#[cfg(unix)]
mod tab_transfer;
mod term;
mod theme;
mod welcome;

use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::process::ExitCode;

#[cfg(not(target_arch = "wasm32"))]
use clap::Parser;
use winit::event_loop::{ControlFlow, EventLoop};

use app::{App, LaunchOptions};
use config::Config;
use pty::UserEvent;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Parser, Debug)]
#[command(
    name = "neko",
    version,
    about = "Neko — a modern, GPU-accelerated terminal emulator (rsko fork) for Wayland and Windows",
    long_about = "Neko (rsko) is a GPU-accelerated terminal emulator written in Rust.\n\
It features unlimited scrollback, crisp FreeType typography, programming ligatures,\n\
incremental find, smooth cursor/scroll animations, tabs, native extensions and a TOML config."
)]
struct Cli {
    /// Path to a TOML configuration file (default: platform config dir, e.g.
    /// ~/.config/rsko/rsko.toml on Linux or %APPDATA%\rsko\rsko.toml on Windows)
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Working directory for the shell
    #[arg(short = 'C', long = "working-directory", value_name = "DIR")]
    working_directory: Option<PathBuf>,

    /// Command to run instead of the default shell (everything after -e)
    #[arg(
        short = 'e',
        long = "command",
        value_name = "COMMAND",
        num_args = 1..,
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    command: Vec<String>,

    /// Windows: run as the resident server process (one process manages multiple windows)
    /// Unix: preload config/fonts and fork a window per client invocation
    #[arg(long)]
    server: bool,

    /// Windows: ask a running server to open a window (or a tab with --tab), then exit
    #[arg(long)]
    client: bool,

    /// With --client: request a new tab instead of a new window
    #[arg(long)]
    tab: bool,

    /// Override the Unix socket path used for server/client communication
    #[arg(long, value_name = "PATH")]
    socket: Option<PathBuf>,

    /// Internal: receive a tab transferred from another rsko window
    #[cfg(unix)]
    #[arg(long, hide = true, value_name = "SOCKET")]
    import_tab: Option<PathBuf>,

    /// Per-user integration: redirect ShellExecute "cmd" launches to Neko and
    /// add "Open in Neko" folder context menus (HKCU only, undo with --uninstall-integration)
    #[arg(long)]
    install_integration: bool,

    /// Remove the per-user integration entries created by --install-integration
    #[arg(long)]
    uninstall_integration: bool,
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WEB_PROXY: std::cell::RefCell<Option<winit::event_loop::EventLoopProxy<UserEvent>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn send_web_event(event: UserEvent) {
    WEB_PROXY.with(|slot| {
        if let Some(proxy) = slot.borrow().as_ref() {
            let _ = proxy.send_event(event);
        }
    });
}

#[cfg(windows)]
fn reg_add(key: &str, value: Option<&str>, data: &str) -> bool {
    // value None => (Default) value.
    let mut cmd = std::process::Command::new("reg.exe");
    cmd.arg("add").arg(key);
    match value {
        Some(v) => { cmd.arg("/v").arg(v); }
        None => { cmd.arg("/ve"); }
    }
    cmd.arg("/d").arg(data).arg("/f");
    cmd.stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn reg_add_empty(key: &str) -> bool {
    std::process::Command::new("reg.exe")
        .args(["add", key, "/ve", "/f"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn reg_delete_value(key: &str, value: Option<&str>) -> bool {
    let mut cmd = std::process::Command::new("reg.exe");
    cmd.arg("delete").arg(key);
    match value {
        Some(v) => { cmd.arg("/v").arg(v); }
        None => { cmd.arg("/ve"); }
    }
    cmd.arg("/f");
    cmd.stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn reg_delete_key(key: &str) -> bool {
    std::process::Command::new("reg.exe")
        .args(["delete", key, "/f"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn message_box(text: &str, title: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (t, c) = (w(text), w(title));
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x40); }
}

#[cfg(windows)]
fn reg_query_value(key: &str, value: &str) -> Option<String> {
    let out = std::process::Command::new("reg.exe")
        .args(["query", key, "/v", value])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(value) {
            let rest = rest.trim_start();
            if !rest.starts_with("REG_") {
                continue;
            }
            let mut it = rest.splitn(2, |c: char| c.is_whitespace());
            let _kind = it.next();
            return Some(it.next().unwrap_or("").trim_start().to_string());
        }
    }
    None
}

#[cfg(windows)]
fn reg_key_exists(key: &str) -> bool {
    std::process::Command::new("reg.exe")
        .args(["query", key])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn restart_explorer() {
    let _ = std::process::Command::new("taskkill")
        .args(["/f", "/im", "explorer.exe"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    std::thread::sleep(std::time::Duration::from_millis(900));
    let _ = std::process::Command::new("explorer.exe").spawn();
}

#[cfg(windows)]
fn message_box_yes_no(text: &str, title: &str) -> i32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (t, c) = (w(text), w(title));
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x24 | 0x10000) }
}

/// Apply/remove the per-user integration (App Paths, AutoRun, context menus,
/// classic context menu). Returns false only when a Windows registry write failed.
#[cfg(windows)]
pub(crate) fn apply_integration(install: bool) -> bool {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return false,
    };
    let exe_s = exe.display().to_string();
    let dir_s = exe.parent().map(|p| p.display().to_string()).unwrap_or_default();
    if install {
        let mut ok = true;
        // Intercept ShellExecute / Run "cmd" (App Paths, per-user).
        let app_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\cmd.exe";
        ok &= reg_add(app_key, None, &exe_s);
        ok &= reg_add(app_key, Some("Path"), &dir_s);
        // Folder context menu entries.
        let menu_cmd = format!("\"{}\" -C \"%V\"", exe_s);
        for base in [
            r"HKCU\Software\Classes\Directory\shell\OpenInNeko",
            r"HKCU\Software\Classes\Directory\Background\shell\OpenInNeko",
            r"HKCU\Software\Classes\Drive\shell\OpenInNeko",
        ] {
            ok &= reg_add(base, None, "在 Neko 中打开");
            let cmd_key = format!("{base}\\command");
            ok &= reg_add(&cmd_key, None, &menu_cmd);
        }
        // Classic context menu: expose the Neko entry on the Windows 11 first level.
        let classic_clsid = r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
        let classic_inproc = format!("{classic_clsid}\\InprocServer32");
        let classic_existed = reg_key_exists(&classic_inproc);
        ok &= reg_add_empty(&classic_inproc);
        ok &= reg_add(
            r"HKCU\Software\Neko",
            Some("ClassicMenuAdded"),
            if classic_existed { "0" } else { "1" },
        );
        // AutoRun interception for bare interactive cmd.
        let cmd_proc_key = r"HKCU\Software\Microsoft\Command Processor";
        let wrapper = exe.with_file_name("neko-autorun.cmd");
        let wrapper_s = wrapper.display().to_string();
        let our_call = format!("call \"{}\"", wrapper_s);
        let existing_autorun = reg_query_value(cmd_proc_key, "AutoRun").unwrap_or_default();
        let mut chain_rest = existing_autorun.trim().to_string();
        if chain_rest == our_call {
            chain_rest.clear();
        } else if let Some(rest) = chain_rest.strip_prefix(&format!("{our_call} & ")) {
            chain_rest = rest.to_string();
        }
        let stored_backup = reg_query_value(r"HKCU\Software\Neko", "PrevAutoRun")
            .filter(|v| !v.trim().is_empty());
        let backup = stored_backup.unwrap_or_else(|| {
            if chain_rest.is_empty() {
                "__NEKO_NONE__".to_string()
            } else {
                chain_rest.clone()
            }
        });
        ok &= reg_add(r"HKCU\Software\Neko", Some("PrevAutoRun"), &backup);
        let batch = format!(
            "@echo off\r\nif defined NEKO_INSIDE exit /b 0\r\nsetlocal EnableDelayedExpansion\r\nset \"cl=!CMDCMDLINE!\"\r\nset cl=!cl:\"=!\r\nset cl=!cl: =!\r\nset \"cs=!ComSpec!\"\r\nset cs=!cs: =!\r\nif /i not \"!cl!\"==\"!cs!\" exit /b 0\r\nstart \"\" \"{}\"\r\nexit\r\n",
            exe_s
        );
        ok &= std::fs::write(&wrapper, batch).is_ok();
        let autorun = if chain_rest.is_empty() { our_call } else { format!("{} & {}", our_call, chain_rest) };
        ok &= reg_add(cmd_proc_key, Some("AutoRun"), &autorun);
        ok
    } else {
        let app_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\cmd.exe";
        reg_delete_value(app_key, Some("Path"));
        reg_delete_value(app_key, None);
        let _ = reg_delete_key(app_key);
        for base in [
            r"HKCU\Software\Classes\Directory\shell\OpenInNeko",
            r"HKCU\Software\Classes\Directory\Background\shell\OpenInNeko",
            r"HKCU\Software\Classes\Drive\shell\OpenInNeko",
        ] {
            let _ = reg_delete_key(base);
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(exe.with_file_name("neko-autorun.cmd"));
        }
        let cmd_proc_key = r"HKCU\Software\Microsoft\Command Processor";
        let prev = reg_query_value(r"HKCU\Software\Neko", "PrevAutoRun");
        match prev.as_deref() {
            Some(p) if !p.is_empty() && p != "__NEKO_NONE__" => {
                let _ = reg_add(cmd_proc_key, Some("AutoRun"), p);
            }
            _ => {
                let _ = reg_delete_value(cmd_proc_key, Some("AutoRun"));
            }
        }
        if reg_query_value(r"HKCU\Software\Neko", "ClassicMenuAdded").as_deref() == Some("1") {
            let _ = reg_delete_key(r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}");
        }
        let first_run = reg_query_value(r"HKCU\Software\Neko", "FirstRunDone");
        let _ = reg_delete_key(r"HKCU\Software\Neko");
        if let Some(v) = first_run {
            let _ = reg_add(r"HKCU\Software\Neko", Some("FirstRunDone"), &v);
        }
        true
    }
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
pub(crate) fn apply_integration(_install: bool) -> bool {
    false
}

#[cfg(windows)]
fn do_integration(install: bool) -> ExitCode {
    let ok = apply_integration(install);
    if std::env::var_os("NEKO_NO_UI").is_none() {
        if install {
            let msg = if ok {
                "已启用 Neko 拦截集成（HKCU）：\n• Win+R / ShellExecute 启动 cmd 会打开 Neko（支持 /c、/k）\n• 开始菜单/快捷方式启动的无参数 cmd 会被 AutoRun 拦截\n• 文件夹/磁盘右键与第一层经典菜单出现“在 Neko 中打开”\n\n之后可在 Neko 内按 Ctrl+Shift+K 输入 setting neko 重新启用。"
            } else {
                "部分注册表项写入失败；可重试或在 Neko 命令面板输入 setting neko。"
            };
            message_box(msg, "Neko 集成");
            if ok {
                restart_explorer();
            }
        } else {
            message_box("已移除 Neko 的用户级集成（HKCU，含 AutoRun 与经典右键菜单）。", "Neko 集成");
            restart_explorer();
        }
    }
    if ok { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
fn do_integration(_install: bool) -> ExitCode {
    eprintln!("--install-integration 仅支持 Windows");
    ExitCode::from(1)
}

/// First-run prompt: ask once whether to make Neko the default terminal /
/// enable the per-user interception. Stores FirstRunDone so it never asks again.
#[cfg(windows)]
fn ask_first_run() {
    if reg_query_value(r"HKCU\Software\Neko", "FirstRunDone").as_deref() == Some("1") {
        return;
    }
    if std::env::var_os("NEKO_NO_UI").is_some() {
        return;
    }
    let answer = message_box_yes_no(
        "是否将 Neko 设为默认终端？\n\n是：自动启用命令拦截（Win+R / 开始菜单的 cmd）、右键“在 Neko 中打开”和经典右键菜单。\n否：不再询问；之后可在 Neko 内按 Ctrl+Shift+K，输入 setting neko 启用。",
        "Neko 首次启动",
    );
    let _ = reg_add(r"HKCU\Software\Neko", Some("FirstRunDone"), "1");
    if answer == 6 {
        let ok = apply_integration(true);
        if ok {
            restart_explorer();
        }
    }
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
fn ask_first_run() {}


#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    #[cfg(windows)]
    if let Some(code) = pty::run_conpty_helper() {
        std::process::exit(code);
    }

    let default_filter = "rsko=info";
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(default_filter))
        .format_timestamp(None)
        .init();

    // ShellExecute / Win+R "cmd" via App Paths passes cmd flags directly
    // (e.g. "/c dir"). Treat that as "cmd.exe <args>" instead of Neko flags.
    let raw: Vec<String> = std::env::args().collect();
    let cli = if raw.len() > 1
        && !raw.iter().any(|a| a == "-e" || a == "--command")
        && (raw[1].eq_ignore_ascii_case("/c") || raw[1].eq_ignore_ascii_case("/k"))
    {
        let mut v = vec![raw[0].clone(), "-e".to_string(), "cmd.exe".to_string()];
        v.extend(raw[1..].iter().cloned());
        Cli::parse_from(v)
    } else {
        Cli::parse_from(raw)
    };

    if cli.install_integration || cli.uninstall_integration {
        return do_integration(cli.install_integration);
    }

    if let Some(dir) = &cli.working_directory {
        if !dir.is_dir() {
            eprintln!("rsko: working directory does not exist: {}", dir.display());
            return ExitCode::from(1);
        }
    }

    #[cfg(windows)]
    {
        let cwd_arg = cli
            .working_directory
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let implicit_client = !cli.server
            && !cli.client
            && cli.command.is_empty()
            && cli.working_directory.is_none()
            && cli.config.is_none();
        if cli.client {
            let req = format!(
                "{}\t{}",
                if cli.tab { "new-tab" } else { "new-window" },
                cwd_arg
            );
            return if platform::client_send(&req) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            };
        }
        if implicit_client && platform::client_send(&format!("new-window\t{cwd_arg}")) {
            return ExitCode::SUCCESS;
        }
        if cli.socket.is_some() {
            eprintln!("rsko: --socket is only supported on Unix");
            return ExitCode::from(1);
        }
        if !cli.client {
            ask_first_run();
        }
        let server_mode = cli.server || implicit_client;
        let config = match Config::load(cli.config.as_deref()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("rsko: {e:#}");
                return ExitCode::from(1);
            }
        };
        if let Err(e) = theme::Theme::from_config(&config.colors) {
            eprintln!("rsko: invalid colors: {e:#}");
            return ExitCode::from(1);
        }
        let config_path = config::resolve_path(cli.config.as_deref());
        let event_loop = match EventLoop::<UserEvent>::with_user_event().build() {
            Ok(el) => el,
            Err(e) => {
                eprintln!("rsko: failed to create event loop: {e}");
                return ExitCode::from(1);
            }
        };
        event_loop.set_control_flow(ControlFlow::Wait);
        let proxy = event_loop.create_proxy();
        platform::start_shader_pipe(proxy.clone());
        platform::start_kitty_pipe(proxy.clone());
        if server_mode {
            platform::start_server_pipe(proxy.clone());
        }
        let launch = LaunchOptions {
            cwd: cli.working_directory,
            command: cli.command,
        };
        let mut manager = app::Manager::new(config, config_path, launch, proxy);
        if let Err(e) = event_loop.run_app(&mut manager) {
            eprintln!("rsko: event loop error: {e}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }

    #[cfg(unix)]
    if let Some(import_sock) = cli.import_tab.clone() {
        let config = match Config::load(cli.config.as_deref()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("rsko: {e:#}");
                return ExitCode::from(1);
            }
        };
        let config_path = config::resolve_path(cli.config.as_deref());
        match tab_transfer::receive_from(&import_sock).and_then(|(data, fd, pid)| {
            match term::Terminal::decode_state(&data) {
                Ok(terminal) => Ok(app::ImportedTab { terminal, fd, pid }),
                Err(e) => {
                    tab_transfer::close_fd(fd);
                    Err(e)
                }
            }
        }) {
            Ok(imported) => {
                let launch = LaunchOptions {
                    cwd: None,
                    command: Vec::new(),
                };
                return match run_gui(config, config_path, launch, None, Some(imported)) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("rsko: {e:#}");
                        ExitCode::from(1)
                    }
                };
            }
            Err(e) => {
                eprintln!("rsko: import tab: {e:#}");
                return ExitCode::from(1);
            }
        }
    }

    #[cfg(unix)]
    {
        let socket = server::socket_path(cli.socket.as_deref());
        if cli.server {
            if let Err(e) = server::run_server(&socket, cli.config.as_deref()) {
                eprintln!("rsko: server: {e:#}");
                return ExitCode::from(1);
            }
            return ExitCode::SUCCESS;
        }
        if let Some(code) = server::try_client(
            &socket,
            cli.config.as_deref(),
            cli.working_directory.as_deref(),
            &cli.command,
        ) {
            return code;
        }
    }
    #[cfg(not(any(unix, windows)))]
    if cli.server || cli.socket.is_some() {
        eprintln!("rsko: --server/--socket are only supported on Unix");
        return ExitCode::from(1);
    }
    #[cfg(not(windows))]
    {
        let config = match Config::load(cli.config.as_deref()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("rsko: {e:#}");
                return ExitCode::from(1);
            }
        };
        let config_path = config::resolve_path(cli.config.as_deref());
        let launch = LaunchOptions {
            cwd: cli.working_directory,
            command: cli.command,
        };
        match run_gui(config, config_path, launch, None, None) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("rsko: {e:#}");
                ExitCode::from(1)
            }
        }
    }
    #[cfg(windows)]
    ExitCode::SUCCESS
}

#[cfg(target_arch = "wasm32")]
mod web_entry {
    use super::*;
    use wasm_bindgen::prelude::*;

    struct ConsoleLogger;

    impl log::Log for ConsoleLogger {
        fn enabled(&self, metadata: &log::Metadata) -> bool {
            metadata.level() <= log::Level::Info
        }
        fn log(&self, record: &log::Record) {
            if !self.enabled(record.metadata()) {
                return;
            }
            if record.level() <= log::Level::Warn {
                web_sys::console::warn_1(&JsValue::from_str(&format!("{}", record.args())));
            } else {
                web_sys::console::log_1(&JsValue::from_str(&format!("{}", record.args())));
            }
        }
        fn flush(&self) {}
    }

    static LOGGER: ConsoleLogger = ConsoleLogger;

    /// Forward clipboard text from a browser `paste` event into the terminal.
    #[wasm_bindgen]
    pub fn rsko_paste_text(text: &str) {
        send_web_event(UserEvent::ClipboardPaste(text.to_string()));
    }

    #[wasm_bindgen(start)]
    pub fn start() {
        let _ = log::set_logger(&LOGGER);
        log::set_max_level(log::LevelFilter::Info);
        std::panic::set_hook(Box::new(|info| {
            web_sys::console::error_1(&JsValue::from_str(&format!("rsko panic: {info}")));
        }));
        let mut config = Config::parse_text(config::DEFAULT_CONFIG).unwrap_or_default();
        if let Ok(global) =
            js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("rskoConfigText"))
        {
            if let Some(text) = global.as_string().filter(|t| !t.trim().is_empty()) {
                match Config::parse_text(&text) {
                    Ok(parsed) => {
                        log::info!(
                            "loaded browser config (text_blink_fade={})",
                            parsed.ui.text_blink_fade
                        );
                        config = parsed;
                    }
                    Err(e) => {
                        web_sys::console::warn_1(&JsValue::from_str(&format!(
                            "rsko: browser config rejected, using defaults: {e}"
                        )));
                    }
                }
            }
        }
        let launch = LaunchOptions {
            cwd: None,
            command: Vec::new(),
        };
        if let Err(e) = run_gui(config, PathBuf::from("rsko.toml"), launch, None, None) {
            web_sys::console::error_1(&JsValue::from_str(&format!("rsko: {e:#}")));
        }
    }
}

pub(crate) fn run_gui(
    config: Config,
    config_path: PathBuf,
    launch: LaunchOptions,
    preloaded_font: Option<font::FontEngine>,
    imported_tab: Option<app::ImportedTab>,
) -> anyhow::Result<()> {
    // Validate the color configuration early for a friendly error.
    theme::Theme::from_config(&config.colors)?;
    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .map_err(|e| anyhow::anyhow!("failed to create event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy = event_loop.create_proxy();
    #[cfg(target_arch = "wasm32")]
    WEB_PROXY.with(|slot| {
        *slot.borrow_mut() = Some(proxy.clone());
    });
    let app = App::new(
        config,
        config_path,
        launch,
        proxy,
        preloaded_font,
        imported_tab,
    );
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        event_loop.spawn_app(app);
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut app = app;
        event_loop
            .run_app(&mut app)
            .map_err(|e| anyhow::anyhow!("event loop error: {e}"))?;
        Ok(())
    }
}
