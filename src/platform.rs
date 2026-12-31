//! Platform-specific runtime helpers: OpenGL/ANGLE discovery on Windows and
//! launching the default browser.
//
//! SPDX-License-Identifier: MPL-2.0

/// Prepare the graphics environment before creating the wgpu instance.
///
/// On Windows wgpu's `GL` backend is OpenGL ES over EGL, which is provided by
/// ANGLE (`libEGL.dll` + `libGLESv2.dll`). ANGLE is not part of Windows itself,
/// but Chromium-based applications ship it. Locate a usable copy and load it
/// explicitly so wgpu's EGL loader (`libloading`) resolves `libEGL.dll`.
pub fn prepare_graphics() {
    #[cfg(windows)]
    windows_angle::prepare();
}

/// Apply platform window chrome. On Windows this enables dark mode and the
/// acrylic (frosted glass) or mica DWM backdrop. No-op elsewhere.
pub fn apply_window_style(window: &winit::window::Window, backdrop: &str) {
    #[cfg(windows)]
    windows_angle::apply_backdrop(window, backdrop);
    #[cfg(not(windows))]
    {
        let _ = (window, backdrop);
    }
}

/// DirectComposition visual attached to the window (Windows/DX12 only).
/// Keeps the composition objects alive while the wgpu surface created from
/// `visual_ptr()` exists.
pub struct CompositionTarget {
    #[cfg(windows)]
    inner: windows_angle::Composition,
    #[cfg(not(windows))]
    _private: (),
}

impl CompositionTarget {
    pub fn new(window: &winit::window::Window) -> Option<Self> {
        #[cfg(windows)]
        {
            windows_angle::create_composition(window).map(|inner| Self { inner })
        }
        #[cfg(not(windows))]
        {
            let _ = window;
            None
        }
    }

    /// Commit the DirectComposition visual tree. Must be called after wgpu
    /// attaches a swapchain to the visual (surface creation / configure).
    pub fn commit(&self) {
        #[cfg(windows)]
        {
            unsafe {
                let _ = self.inner.device.Commit();
            }
        }
    }

    /// Raw `IDCompositionVisual*` for `wgpu::SurfaceTargetUnsafe::CompositionVisual`.
    pub fn visual_ptr(&self) -> *mut std::ffi::c_void {
        #[cfg(windows)]
        {
            use windows::core::Interface;
            self.inner.visual.as_raw()
        }
        #[cfg(not(windows))]
        {
            std::ptr::null_mut()
        }
    }
}

/// Remove the no-redirection-bitmap style again when falling back to a
/// non-DirectComposition (e.g. OpenGL/ANGLE) window surface.
pub fn clear_no_redirection(window: &winit::window::Window) {
    #[cfg(windows)]
    windows_angle::clear_no_redirection(window);
    #[cfg(not(windows))]
    {
        let _ = window;
    }
}

/// Open a URL with the system's default handler.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        windows_angle::shell_open(url);
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

#[cfg(windows)]
mod windows_angle {
    use std::ffi::{c_void, OsStr};
    use std::io::{Read, Seek, SeekFrom};
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::ptr;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
        fn SetDllDirectoryW(lp_path_name: *const u16) -> i32;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    #[repr(C)]
    struct AccentPolicy {
        state: i32,
        flags: u32,
        gradient_color: u32,
        animation_id: u32,
    }

    #[repr(C)]
    struct WinCompAttrData {
        attribute: i32,
        data: *mut c_void,
        size_of_data: usize,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowCompositionAttribute(hwnd: *mut c_void, data: *mut WinCompAttrData) -> i32;
        fn GetWindowLongPtrW(hwnd: *mut c_void, n_index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: *mut c_void, n_index: i32, dw_new_long: isize) -> isize;
    }

    pub struct Composition {
        pub device: windows::Win32::Graphics::DirectComposition::IDCompositionDevice,
        _target: windows::Win32::Graphics::DirectComposition::IDCompositionTarget,
        pub visual: windows::Win32::Graphics::DirectComposition::IDCompositionVisual,
    }

    /// Create a DirectComposition visual tree attached to the window's HWND.
    /// A DXGI device from a D3D11 device is required to create the composition
    /// device; the visual itself receives the wgpu DX12 composition swapchain.
    pub fn create_composition(window: &winit::window::Window) -> Option<Composition> {
        use windows::core::Interface;
        use windows::Win32::Foundation::{HMODULE, HWND};
        use windows::Win32::Graphics::Direct3D::{
            D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0,
        };
        use windows::Win32::Graphics::Direct3D11::{
            D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
        };
        use windows::Win32::Graphics::DirectComposition::{
            DCompositionCreateDevice, IDCompositionDevice, IDCompositionVisual,
        };
        use windows::Win32::Graphics::Dxgi::IDXGIDevice;
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

        let handle = window.window_handle().ok()?;
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return None;
        };
        let hwnd = HWND(win.hwnd.get() as *mut c_void);
        unsafe {
            let mut device: Option<ID3D11Device> = None;
            let mut context: Option<ID3D11DeviceContext> = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .ok()?;
            let device = device?;
            let dxgi: IDXGIDevice = device.cast().ok()?;
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi).ok()?;
            let target = dcomp.CreateTargetForHwnd(hwnd, true).ok()?;
            let visual: IDCompositionVisual = dcomp.CreateVisual().ok()?;
            target.SetRoot(&visual).ok()?;
            dcomp.Commit().ok()?;
            // Without this style the window's own white background brush is
            // composited behind the visual tree, hiding the desktop/acrylic.
            const GWL_EXSTYLE: i32 = -20;
            const WS_EX_NOREDIRECTIONBITMAP: isize = 0x0020_0000;
            let ex = GetWindowLongPtrW(hwnd.0, GWL_EXSTYLE);
            if (ex & WS_EX_NOREDIRECTIONBITMAP) == 0 {
                SetWindowLongPtrW(hwnd.0, GWL_EXSTYLE, ex | WS_EX_NOREDIRECTIONBITMAP);
            }
            Some(Composition {
                device: dcomp,
                _target: target,
                visual,
            })
        }
    }

    pub fn clear_no_redirection(window: &winit::window::Window) {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return;
        };
        let hwnd = win.hwnd.get() as *mut c_void;
        unsafe {
            const GWL_EXSTYLE: i32 = -20;
            const WS_EX_NOREDIRECTIONBITMAP: isize = 0x0020_0000;
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex & !WS_EX_NOREDIRECTIONBITMAP);
        }
    }

    pub fn apply_backdrop(window: &winit::window::Window, backdrop: &str) {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return;
        };
        let hwnd = win.hwnd.get() as *mut c_void;
        let backdrop_type: i32 = if backdrop == "mica" { 2 } else { 3 };
        unsafe {
            // Rounded corners: DWMWA_WINDOW_CORNER_PREFERENCE=33, ROUND=2.
            let round: i32 = 2;
            let _ = DwmSetWindowAttribute(hwnd, 33, &round as *const i32 as *const c_void, 4);
            // No 1px DWM border: DWMWA_BORDER_COLOR=34, DWMWA_COLOR_NONE.
            let no_border: u32 = 0xFFFF_FFFE;
            let _ = DwmSetWindowAttribute(hwnd, 34, &no_border as *const u32 as *const c_void, 4);
            if backdrop.is_empty() || backdrop == "none" {
                return;
            }
            // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const c_void, 4);
            // DWMWA_SYSTEMBACKDROP_TYPE = 38 (2 = mica, 3 = acrylic).
            let hr = DwmSetWindowAttribute(
                hwnd,
                38,
                &backdrop_type as *const i32 as *const c_void,
                4,
            );
            if hr < 0 {
                // Windows 10 fallback: ACCENT_ENABLE_ACRYLICBLURBEHIND.
                let policy = AccentPolicy {
                    state: 4,
                    flags: 2,
                    gradient_color: 0x99202020,
                    animation_id: 0,
                };
                let mut data = WinCompAttrData {
                    attribute: 19,
                    data: &policy as *const AccentPolicy as *mut c_void,
                    size_of_data: std::mem::size_of::<AccentPolicy>(),
                };
                SetWindowCompositionAttribute(hwnd, &mut data);
            }
        }
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> *mut c_void;
    }

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(Some(0)).collect()
    }

    /// True when `path` is a 64-bit (x86_64) PE image. ANGLE from 32-bit
    /// applications cannot be loaded into a 64-bit neko process.
    fn is_x64_pe(path: &Path) -> bool {
        let Ok(mut file) = std::fs::File::open(path) else {
            return false;
        };
        let mut dos = [0u8; 0x40];
        if file.read_exact(&mut dos).is_err() || &dos[0..2] != b"MZ" {
            return false;
        }
        let pe_off = u32::from_le_bytes([dos[0x3c], dos[0x3d], dos[0x3e], dos[0x3f]]) as u64;
        if file.seek(SeekFrom::Start(pe_off)).is_err() {
            return false;
        }
        let mut header = [0u8; 6];
        if file.read_exact(&mut header).is_err() {
            return false;
        }
        &header[0..4] == b"PE\0\0" && u16::from_le_bytes([header[4], header[5]]) == 0x8664
    }

    fn has_angle(dir: &Path) -> bool {
        let egl = dir.join("libEGL.dll");
        let gles = dir.join("libGLESv2.dll");
        egl.is_file() && gles.is_file() && is_x64_pe(&egl) && is_x64_pe(&gles)
    }

    fn push_with_subdirs(out: &mut Vec<PathBuf>, dir: PathBuf) {
        out.push(dir.clone());
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    out.push(path);
                }
            }
        }
    }

    /// Candidate directories that may contain a usable copy of ANGLE, in
    /// priority order. The first five groups are the supported locations;
    /// the remaining entries are well-known applications that bundle ANGLE.
    fn angle_candidates() -> Vec<PathBuf> {
        let mut out = Vec::new();
        // 1. Explicit override.
        if let Some(dir) = std::env::var_os("RSKO_ANGLE_DIR") {
            out.push(PathBuf::from(dir));
        }
        // 2. Beside the executable (manually copied DLLs).
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                out.push(dir.to_path_buf());
            }
        }
        // 3. Standard Chromium browser locations.
        let mut roots: Vec<PathBuf> = Vec::new();
        for var in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(pf) = std::env::var_os(var) {
                let pf = PathBuf::from(pf);
                roots.push(pf.join("Microsoft").join("Edge").join("Application"));
                roots.push(pf.join("Google").join("Chrome").join("Application"));
                roots.push(
                    pf.join("Microsoft")
                        .join("EdgeWebView")
                        .join("Application"),
                );
            }
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let local = PathBuf::from(local);
            roots.push(local.join("Google").join("Chrome").join("Application"));
            roots.push(local.join("Microsoft").join("EdgeWebView").join("Application"));
        }
        // Edge/Chrome keep the DLLs under <Application><version>.
        for dir in roots {
            push_with_subdirs(&mut out, dir);
        }
        // 4. Well-known applications that bundle an x64 ANGLE build.
        let mut pf_roots: Vec<PathBuf> = Vec::new();
        for var in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(pf) = std::env::var_os(var) {
                pf_roots.push(PathBuf::from(pf));
            }
        }
        for pf in &pf_roots {
            out.push(pf.join("PiliPlus"));
        }
        for pf in &pf_roots {
            // Steam ships CEF (and ANGLE) in a stable directory.
            out.push(
                pf.join("Steam")
                    .join("bin")
                    .join("cef")
                    .join("cef.win64"),
            );
            // Tencent QQNT / Weixin keep the DLLs in a versioned folder.
            push_with_subdirs(&mut out, pf.join("Tencent").join("QQNT").join("versions"));
            push_with_subdirs(&mut out, pf.join("Tencent").join("Weixin"));
            out.push(pf.join("Netease").join("GameViewer").join("bin"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            // JianyingPro (CapCut) stores ANGLE under Apps\<version>\VEAngle.
            let apps = PathBuf::from(&local).join("JianyingPro").join("Apps");
            if let Ok(entries) = std::fs::read_dir(&apps) {
                for entry in entries.flatten() {
                    let ve_angle = entry.path().join("VEAngle");
                    if ve_angle.is_dir() {
                        out.push(ve_angle);
                    }
                }
            }
            // Per-user QQNT installs.
            push_with_subdirs(
                &mut out,
                PathBuf::from(&local)
                    .join("Programs")
                    .join("Tencent")
                    .join("QQNT")
                    .join("versions"),
            );
        }
        out
    }

    fn try_load(dir: &Path) -> bool {
        // Make dependent-DLL lookups (d3dcompiler_47.dll, ...) resolve from the
        // ANGLE directory, then preload ANGLE so wgpu's EGL loader picks up
        // the already-loaded modules regardless of its search flags.
        let dir_w = wide(dir.as_os_str());
        unsafe { SetDllDirectoryW(dir_w.as_ptr()) };
        for name in ["libGLESv2.dll", "libEGL.dll"] {
            let path = dir.join(name);
            let path_w = wide(path.as_os_str());
            let handle = unsafe { LoadLibraryW(path_w.as_ptr()) };
            if handle.is_null() {
                log::debug!(
                    "cannot load {}: {}",
                    path.display(),
                    std::io::Error::last_os_error()
                );
                return false;
            }
        }
        true
    }

    pub fn prepare() {
        for dir in angle_candidates() {
            if !has_angle(&dir) {
                continue;
            }
            if try_load(&dir) {
                log::info!("using ANGLE (OpenGL ES / EGL) from {}", dir.display());
                return;
            }
        }
        log::info!(
            "no usable 64-bit ANGLE (libEGL.dll/libGLESv2.dll) found; set RSKO_ANGLE_DIR, \
             or copy libEGL.dll, libGLESv2.dll and d3dcompiler_47.dll next to rsko.exe"
        );
    }

    pub fn shell_open(url: &str) {
        let op = wide(OsStr::new("open"));
        let file = wide(OsStr::new(url));
        let res = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                ptr::null(),
                ptr::null(),
                1, // SW_SHOWNORMAL
            )
        };
        if (res as isize) <= 32 {
            log::warn!(
                "ShellExecuteW failed to open {url} (code {})",
                res as isize
            );
        }
    }
}

/// Start a Windows named-pipe server that accepts shader payloads
/// (`\.\pipe\neko-shader`) from tools/neko-shader.py. ConPTY strips custom
/// DCS sequences, so Windows uses this side channel instead of stdio escapes.
pub fn start_shader_pipe(proxy: winit::event_loop::EventLoopProxy<crate::pty::UserEvent>) {
    #[cfg(windows)]
    {
        std::thread::Builder::new()
            .name("rsko-shader-pipe".into())
            .spawn(move || unsafe {
                #[link(name = "kernel32")]
                unsafe extern "system" {
                    fn CreateNamedPipeW(
                        lp_name: *const u16,
                        dw_open_mode: u32,
                        dw_pipe_mode: u32,
                        n_max_instances: u32,
                        n_out_buffer_size: u32,
                        n_in_buffer_size: u32,
                        n_default_time_out: u32,
                        lp_security_attributes: *const std::ffi::c_void,
                    ) -> *mut std::ffi::c_void;
                    fn ConnectNamedPipe(
                        h_named_pipe: *mut std::ffi::c_void,
                        lp_overlapped: *mut std::ffi::c_void,
                    ) -> i32;
                    fn ReadFile(
                        h_file: *mut std::ffi::c_void,
                        lp_buffer: *mut u8,
                        n_number_of_bytes_to_read: u32,
                        lp_number_of_bytes_read: *mut u32,
                        lp_overlapped: *mut std::ffi::c_void,
                    ) -> i32;
                    fn DisconnectNamedPipe(h_named_pipe: *mut std::ffi::c_void) -> i32;
                    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
                }
                let name: Vec<u16> = "\\\\.\\pipe\\rsko-shader"
                    .encode_utf16()
                    .chain(Some(0))
                    .collect();
                loop {
                    // PIPE_ACCESS_INBOUND, PIPE_TYPE_BYTE | PIPE_WAIT |
                    // PIPE_REJECT_REMOTE_CLIENTS, 1 instance, 4 MiB in-buffer.
                    let pipe = CreateNamedPipeW(
                        name.as_ptr(),
                        0x0000_0001,
                        0x0000_0008,
                        1,
                        0,
                        4 * 1024 * 1024,
                        0,
                        std::ptr::null(),
                    );
                    if pipe.is_null() || pipe as isize == -1 {
                        break;
                    }
                    if ConnectNamedPipe(pipe, std::ptr::null_mut()) == 0 {
                        CloseHandle(pipe);
                        continue;
                    }
                    let mut data = Vec::new();
                    let mut buf = [0u8; 65536];
                    loop {
                        let mut read = 0u32;
                        if ReadFile(
                            pipe,
                            buf.as_mut_ptr(),
                            buf.len() as u32,
                            &mut read,
                            std::ptr::null_mut(),
                        ) == 0
                            || read == 0
                        {
                            break;
                        }
                        data.extend_from_slice(&buf[..read as usize]);
                        if data.len() > 8 * 1024 * 1024 {
                            break;
                        }
                    }
                    DisconnectNamedPipe(pipe);
                    CloseHandle(pipe);
                    if !data.is_empty() {
                        let _ = proxy.send_event(crate::pty::UserEvent::Shader(data));
                    }
                }
            })
            .ok();
    }
    #[cfg(not(windows))]
    {
        let _ = proxy;
    }
}

/// P3: named pipe server for foot-style client/server multi-window launches.
/// Clients write one UTF-8 line: "new-window\t<cwd>" or "new-tab\t<cwd>".
#[cfg(windows)]
const SERVER_PIPE_NAME: &str = "\\\\.\\pipe\\neko-server";

#[cfg(windows)]
pub fn start_server_pipe(proxy: winit::event_loop::EventLoopProxy<crate::pty::UserEvent>) {
    std::thread::Builder::new()
        .name("neko-server-pipe".into())
        .spawn(move || unsafe {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn CreateNamedPipeW(
                    lp_name: *const u16,
                    dw_open_mode: u32,
                    dw_pipe_mode: u32,
                    n_max_instances: u32,
                    n_out_buffer_size: u32,
                    n_in_buffer_size: u32,
                    n_default_time_out: u32,
                    lp_security_attributes: *const std::ffi::c_void,
                ) -> *mut std::ffi::c_void;
                fn ConnectNamedPipe(
                    h_named_pipe: *mut std::ffi::c_void,
                    lp_overlapped: *mut std::ffi::c_void,
                ) -> i32;
                fn ReadFile(
                    h_file: *mut std::ffi::c_void,
                    lp_buffer: *mut u8,
                    n_number_of_bytes_to_read: u32,
                    lp_number_of_bytes_read: *mut u32,
                    lp_overlapped: *mut std::ffi::c_void,
                ) -> i32;
                fn DisconnectNamedPipe(h_named_pipe: *mut std::ffi::c_void) -> i32;
                fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
            }
            let name: Vec<u16> = SERVER_PIPE_NAME.encode_utf16().chain(Some(0)).collect();
            loop {
                // PIPE_ACCESS_INBOUND | PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS
                let pipe = CreateNamedPipeW(
                    name.as_ptr(),
                    0x0000_0001,
                    0x0000_0008,
                    255,
                    0,
                    65536,
                    0,
                    std::ptr::null(),
                );
                if pipe.is_null() || pipe as isize == -1 {
                    break;
                }
                if ConnectNamedPipe(pipe, std::ptr::null_mut()) == 0 {
                    CloseHandle(pipe);
                    continue;
                }
                let mut data = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let mut read = 0u32;
                    if ReadFile(
                        pipe,
                        buf.as_mut_ptr(),
                        buf.len() as u32,
                        &mut read,
                        std::ptr::null_mut(),
                    ) == 0
                        || read == 0
                    {
                        break;
                    }
                    data.extend_from_slice(&buf[..read as usize]);
                    if data.len() > 4096 {
                        break;
                    }
                }
                DisconnectNamedPipe(pipe);
                CloseHandle(pipe);
                if !data.is_empty() {
                    let line = String::from_utf8_lossy(&data).trim().to_string();
                    if !line.is_empty() {
                        let _ = proxy.send_event(crate::pty::UserEvent::ServerRequest(line));
                    }
                }
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_server_pipe(proxy: winit::event_loop::EventLoopProxy<crate::pty::UserEvent>) {
    let _ = proxy;
}

/// P3: send a request line to a running server's named pipe.
#[cfg(windows)]
pub fn client_send(line: &str) -> bool {
    unsafe {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn CreateFileW(
                lp_file_name: *const u16,
                dw_desired_access: u32,
                dw_share_mode: u32,
                lp_security_attributes: *const std::ffi::c_void,
                dw_creation_disposition: u32,
                dw_flags_and_attributes: u32,
                h_template_file: *mut std::ffi::c_void,
            ) -> *mut std::ffi::c_void;
            fn WriteFile(
                h_file: *mut std::ffi::c_void,
                lp_buffer: *const u8,
                n_number_of_bytes_to_write: u32,
                lp_number_of_bytes_written: *mut u32,
                lp_overlapped: *mut std::ffi::c_void,
            ) -> i32;
            fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
        }
        let name: Vec<u16> = SERVER_PIPE_NAME.encode_utf16().chain(Some(0)).collect();
        // GENERIC_WRITE | OPEN_EXISTING | FILE_ATTRIBUTE_NORMAL
        let h = CreateFileW(
            name.as_ptr(),
            0x4000_0000,
            3,
            std::ptr::null(),
            3,
            0x80,
            std::ptr::null_mut(),
        );
        if h.is_null() || h as isize == -1 {
            return false;
        }
        let mut data = line.as_bytes().to_vec();
        data.push(b'\n');
        let mut written = 0u32;
        let ok = WriteFile(
            h,
            data.as_ptr(),
            data.len() as u32,
            &mut written,
            std::ptr::null_mut(),
        ) != 0;
        CloseHandle(h);
        ok
    }
}

#[cfg(not(windows))]
pub fn client_send(line: &str) -> bool {
    let _ = line;
    false
}

/// P4: global cursor position in screen pixels (physical).
#[cfg(windows)]
pub fn cursor_screen_pos() -> Option<(f32, f32)> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(lp_point: *mut Point) -> i32;
    }
    let mut p = Point { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut p) } != 0 {
        Some((p.x as f32, p.y as f32))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn cursor_screen_pos() -> Option<(f32, f32)> {
    None
}

/// P4: is the left mouse button currently held down?
#[cfg(windows)]
pub fn left_mouse_down() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAsyncKeyState(vk: i32) -> i16;
    }
    unsafe { (GetAsyncKeyState(0x01) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
pub fn left_mouse_down() -> bool {
    false
}

/// KGP side channel: ConPTY strips APC sequences, so tools can send
/// "G<control>;<base64>" (or full "\x1b_G...") through \\.\pipe\neko-kitty.
#[cfg(windows)]
pub fn start_kitty_pipe(proxy: winit::event_loop::EventLoopProxy<crate::pty::UserEvent>) {
    std::thread::Builder::new()
        .name("neko-kitty-pipe".into())
        .spawn(move || unsafe {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn CreateNamedPipeW(lp_name: *const u16, dw_open_mode: u32, dw_pipe_mode: u32, n_max_instances: u32, n_out_buffer_size: u32, n_in_buffer_size: u32, n_default_time_out: u32, lp_security_attributes: *const std::ffi::c_void) -> *mut std::ffi::c_void;
                fn ConnectNamedPipe(h_named_pipe: *mut std::ffi::c_void, lp_overlapped: *mut std::ffi::c_void) -> i32;
                fn ReadFile(h_file: *mut std::ffi::c_void, lp_buffer: *mut u8, n_number_of_bytes_to_read: u32, lp_number_of_bytes_read: *mut u32, lp_overlapped: *mut std::ffi::c_void) -> i32;
                fn DisconnectNamedPipe(h_named_pipe: *mut std::ffi::c_void) -> i32;
                fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
            }
            let name: Vec<u16> = "\\\\.\\pipe\\neko-kitty".encode_utf16().chain(Some(0)).collect();
            loop {
                let pipe = CreateNamedPipeW(name.as_ptr(), 0x0000_0001, 0x0000_0008, 255, 0, 8 * 1024 * 1024, 0, std::ptr::null());
                if pipe.is_null() || pipe as isize == -1 { break; }
                if ConnectNamedPipe(pipe, std::ptr::null_mut()) == 0 { CloseHandle(pipe); continue; }
                let mut data = Vec::new();
                let mut buf = [0u8; 65536];
                loop {
                    let mut read = 0u32;
                    if ReadFile(pipe, buf.as_mut_ptr(), buf.len() as u32, &mut read, std::ptr::null_mut()) == 0 || read == 0 { break; }
                    data.extend_from_slice(&buf[..read as usize]);
                    if data.len() > 32 * 1024 * 1024 { break; }
                }
                DisconnectNamedPipe(pipe);
                CloseHandle(pipe);
                if !data.is_empty() {
                    // Accept either a bare "G..." payload or a full APC (ESC _ ... ESC \).
                    let payload = if data.starts_with(&[0x1b, b'_']) {
                        let end = data.len().saturating_sub(2);
                        data[2..end].to_vec()
                    } else { data };
                    let _ = proxy.send_event(crate::pty::UserEvent::Kitty(payload));
                }
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_kitty_pipe(proxy: winit::event_loop::EventLoopProxy<crate::pty::UserEvent>) {
    let _ = proxy;
}
