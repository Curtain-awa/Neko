//! Fastfetch-style startup banner (P0): OS logo on the left, device info on
//! the right. Printed into the terminal buffer before the shell prompt.

use std::fmt::Write as _;

pub struct BannerInfo<'a> {
    pub font: &'a str,
    pub gpu: String,
    pub shell: String,
}

const RESET: &str = "\x1b[0m";

fn fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}

/// Windows 11 style four-pane logo built from full blocks. Each line is
/// already padded to a fixed visible width so the info column lines up.
fn logo_lines() -> Vec<String> {
    let r = fg(80, 220, 255);
    let b = fg(0, 120, 212);
    let pane = "███████";
    let pad = "  ";
    let line_a = format!("{r}{pad}{pane}{RESET}   {r}{pane}{RESET}          ");
    let line_b = format!("{b}{pad}{pane}{RESET}   {b}{pane}{RESET}          ");
    let blank = format!("{RESET}{}          ", " ".repeat(22));
    vec![
        line_a.clone(),
        line_a.clone(),
        line_b.clone(),
        line_b.clone(),
        blank,
        line_a.clone(),
        line_a,
        line_b.clone(),
        line_b,
    ]
}

pub fn render(info: &BannerInfo) -> String {
    let sys = SysInfo::collect();
    let accent = fg(97, 175, 239);
    let value = fg(220, 223, 228);
    let muted = fg(93, 103, 122);
    let title = format!("\x1b[1m{}{}", fg(86, 182, 194), "");
    let dim = format!("\x1b[2m{}{}", muted, "");

    let mut right: Vec<String> = Vec::new();
    right.push(format!("{title}{}{RESET}", sys.host_user));
    right.push(format!(
        "{dim}{}{RESET}",
        "──────────────────────────"
    ));
    let rows: [(&str, String); 10] = [
        ("OS", sys.os.clone()),
        ("Host", format!("{} ({})", sys.host, std::env::consts::ARCH)),
        ("CPU", sys.cpu.clone()),
        ("GPU", info.gpu.clone()),
        ("Memory", sys.memory.clone()),
        ("Display", sys.display.clone()),
        ("Shell", info.shell.clone()),
        ("Font", info.font.to_string()),
        ("Terminal", format!("Neko {}", env!("CARGO_PKG_VERSION"))),
        ("Theme", "Kitty".into()),
    ];
    for (k, v) in rows {
        right.push(format!(
            "{accent}{k:<9}{RESET} {value}{v}{RESET}"
        ));
    }

    let logo = logo_lines();
    let total = logo.len().max(right.len());
    let mut out = String::new();
    if crate::app::new_year_2027_active() {
        // New Year 2027 Easter egg: festive line above the fastfetch-style banner.
        out.push_str(&fg(255, 214, 102));
        out.push_str("\x1b[1m🎉 元旦快乐 2027 · Happy New Year 2027 🎉\x1b[0m");
        out.push_str("\r\n");
    }
    for i in 0..total {
        match logo.get(i) {
            Some(l) => out.push_str(l),
            None => {
                let _ = write!(out, "{:width$}", "", width = 26);
            }
        }
        if let Some(r) = right.get(i) {
            out.push_str(r);
        }
        out.push_str("\r\n");
    }
    out.push_str(RESET);
    out.push_str("\r\n");
    out
}

struct SysInfo {
    host_user: String,
    host: String,
    os: String,
    cpu: String,
    memory: String,
    display: String,
}

impl SysInfo {
    fn collect() -> Self {
        let host = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "localhost".into());
        let user = std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_else(|_| "user".into());
        let (os, _kernel) = os_info();
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let mut cpu = cpu_brand();
        if cpu.is_empty() {
            cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "CPU".into());
        }
        let cpu = format!("{cpu} ({threads} threads)");
        let memory = memory_info();
        let display = display_info();
        Self {
            host_user: format!("{user}@{host}"),
            host,
            os,
            cpu,
            memory,
            display,
        }
    }
}

#[cfg(windows)]
fn os_info() -> (String, String) {
    #[repr(C)]
    struct OsVersionInfoW {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
    }
    let mut v = OsVersionInfoW {
        size: std::mem::size_of::<OsVersionInfoW>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
    };
    unsafe {
        RtlGetVersion(&mut v);
    }
    let name = match (v.major, v.build) {
        (10, b) if b >= 22000 => "Windows 11",
        (10, _) => "Windows 10",
        (6, 3) => "Windows 8.1",
        (6, 2) => "Windows 8",
        (6, 1) => "Windows 7",
        _ => "Windows",
    };
    (
        format!("{name} (Build {})", v.build),
        format!("{}.{}.{}", v.major, v.minor, v.build),
    )
}

#[cfg(not(windows))]
fn os_info() -> (String, String) {
    (
        format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        String::new(),
    )
}

#[cfg(windows)]
fn memory_info() -> String {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page: u64,
        avail_page: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut m = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page: 0,
        avail_page: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended: 0,
    };
    unsafe {
        GlobalMemoryStatusEx(&mut m);
    }
    let total = m.total_phys as f64 / 1024.0 / 1024.0 / 1024.0;
    let used = (m.total_phys - m.avail_phys) as f64 / 1024.0 / 1024.0 / 1024.0;
    format!("{used:.1} / {total:.1} GiB ({} %)", m.memory_load)
}

#[cfg(not(windows))]
fn memory_info() -> String {
    String::new()
}

#[cfg(windows)]
fn display_info() -> String {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetSystemMetrics(n_index: i32) -> i32;
    }
    unsafe { format!("{}x{}", GetSystemMetrics(0), GetSystemMetrics(1)) }
}

#[cfg(not(windows))]
fn display_info() -> String {
    String::new()
}

#[cfg(target_arch = "x86_64")]
fn cpu_brand() -> String {
    unsafe {
        let ext = std::arch::x86_64::__cpuid(0x8000_0000).eax;
        if ext < 0x8000_0004 {
            return String::new();
        }
        let mut bytes = Vec::with_capacity(48);
        for leaf in 0x8000_0002..=0x8000_0004 {
            let r = std::arch::x86_64::__cpuid(leaf);
            bytes.extend_from_slice(&r.eax.to_le_bytes());
            bytes.extend_from_slice(&r.ebx.to_le_bytes());
            bytes.extend_from_slice(&r.ecx.to_le_bytes());
            bytes.extend_from_slice(&r.edx.to_le_bytes());
        }
        String::from_utf8_lossy(&bytes)
            .trim_matches('\0')
            .trim()
            .to_string()
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn cpu_brand() -> String {
    String::new()
}

use std::path::{Path, PathBuf};

/// Locate a bundled fastfetch next to the executable (fastfetch\fastfetch.exe
/// or fastfetch.exe) together with its Chinese config.
pub fn find_fastfetch() -> Option<(PathBuf, PathBuf)> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for ff in [
        dir.join("fastfetch").join("fastfetch.exe"),
        dir.join("fastfetch.exe"),
    ] {
        if ff.is_file() {
            let cfg = ff.parent()?.join("fastfetch.jsonc");
            if cfg.is_file() {
                return Some((ff, cfg));
            }
        }
    }
    None
}

/// Build the shell command line that runs fastfetch before the interactive
/// prompt. Supports cmd.exe and PowerShell; returns None for other shells or
/// when the configured shell already has explicit arguments.
pub fn fastfetch_shell_args(
    shell_program: Option<&str>,
    shell_args_empty: bool,
    ff: &Path,
    cfg: &Path,
) -> Option<(String, Vec<String>)> {
    if !shell_args_empty {
        return None;
    }
    let prog = shell_program
        .filter(|p| !p.trim().is_empty())
        .map(str::to_string)
        .or_else(|| std::env::var("COMSPEC").ok().filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| "cmd.exe".into());
    let base = Path::new(&prog).file_name()?.to_string_lossy().to_lowercase();
    let ffq = ff.display().to_string();
    let cfgq = cfg.display().to_string();
    if base.starts_with("cmd") {
        // cmd /K + portable-pty quoting does not survive nested double quotes,
        // so only use unquoted paths here; paths with spaces fall back to the
        // built-in banner.
        if ffq.contains(' ') || cfgq.contains(' ') {
            return None;
        }
        let new_year = if crate::app::new_year_2027_active() {
            "echo 🎉 元旦快乐 2027 · Happy New Year 2027 🎉 & "
        } else {
            ""
        };
        let line = format!("cls & {new_year}{ffq} --pipe false --config {cfgq}");
        // /S makes cmd strip the outer quotes added by Windows argument quoting.
        Some((prog, vec!["/S".into(), "/K".into(), line]))
    } else if base.starts_with("powershell") || base.starts_with("pwsh") {
        let new_year = if crate::app::new_year_2027_active() {
            "Write-Host '🎉 元旦快乐 2027 · Happy New Year 2027 🎉'; "
        } else {
            ""
        };
        let line = format!("Clear-Host; {new_year}& '{ffq}' --pipe false --config '{cfgq}'");
        Some((prog, vec!["-NoLogo".into(), "-NoExit".into(), "-Command".into(), line]))
    } else {
        None
    }
}
