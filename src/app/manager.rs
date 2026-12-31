//! Multi-window manager for the Windows resident server (--server).
//!
//! One process owns any number of Neko windows (each an `App`). Background
//! threads (PTY readers, named pipes) deliver `UserEvent`s to the single winit
//! event loop; this manager routes them to the owning window. The cube/panel
//! overlays see tabs from every window through the global registry.
//!
//! SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::WindowId;

use super::{alloc_tab_id, set_cube_entries, App, CubeEntry, DragUi, LaunchOptions, TabSession};
use crate::config::Config;
use crate::pty::UserEvent;

#[derive(Clone)]
struct GlobalDrag {
    source_seq: u64,
    tab_id: u64,
    title: String,
}

impl App {
    /// Create a new tab running the configured shell in `cwd` (used by
    /// --client --tab and the panel's N key).
    pub fn new_tab_with_cwd(&mut self, cwd: Option<PathBuf>) -> Option<u64> {
        let id = self.create_tab_cmd(cwd, None)?;
        self.activate_tab(id);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        Some(id)
    }

    /// Create a new tab for a command such as an SSH profile.
    pub fn new_tab_with_command(
        &mut self,
        _title: Option<String>,
        cwd: Option<PathBuf>,
        command: Option<Vec<String>>,
    ) -> Option<u64> {
        let id = self.create_tab_cmd(cwd, command)?;
        self.activate_tab(id);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        Some(id)
    }

    fn create_tab_cmd(&mut self, cwd: Option<PathBuf>, command: Option<Vec<String>>) -> Option<u64> {
        let id = alloc_tab_id();
        self.next_tab_id = self.next_tab_id.max(id);
        match self.make_tab_session_cmd(id, cwd.as_deref(), command.as_deref()) {
            Ok(tab) => {
                self.inactive_tabs.insert(id, tab);
                self.tabs.push(id);
                log::info!("created tab {id} ({} tabs total)", self.tabs.len());
                self.notify_extensions_tab_created(id);
                Some(id)
            }
            Err(e) => {
                log::error!("failed to create tab: {e:#}");
                None
            }
        }
    }

    /// Remove a tab (active or background) and return its live session so it
    /// can be moved to another window without killing its shell.
    pub fn take_tab(&mut self, tab_id: u64) -> Option<TabSession> {
        let idx = self.tab_index(tab_id)?;
        if tab_id != self.active_tab {
            let tab = self.inactive_tabs.remove(&tab_id)?;
            self.tabs.remove(idx);
            self.preview_dirty.remove(&tab_id);
            return Some(tab);
        }
        // Active tab: first create a fresh donor tab, then swap it in.
        let donor_id = self.create_tab()?;
        let donor = self.inactive_tabs.remove(&donor_id)?;
        self.preview_dirty.remove(&tab_id);
        let st = self.state.as_mut()?;
        let old = st.swap_session(tab_id, donor);
        self.active_tab = donor_id;
        self.tabs.retain(|id| *id != tab_id);
        self.tabs.retain(|id| *id != donor_id);
        self.tabs.push(donor_id);
        self.background.begin_entry(donor_id, Instant::now());
        self.apply_active_title();
        self.notify_extensions_tab_closed(tab_id);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        Some(old)
    }

    /// Adopt a tab taken from another window (PTY and scrollback preserved).
    pub fn adopt_tab(&mut self, tab: TabSession) {
        let id = tab.id;
        self.next_tab_id = self.next_tab_id.max(id);
        self.inactive_tabs.insert(id, tab);
        self.tabs.push(id);
        self.activate_tab(id);
    }
}

pub struct Manager {
    config: Config,
    config_path: PathBuf,
    proxy: EventLoopProxy<UserEvent>,
    apps: Vec<App>,
    pending: Vec<LaunchOptions>,
    started: bool,
    next_window_seq: u64,
    drag: Option<GlobalDrag>,
}

impl Manager {
    pub fn new(
        config: Config,
        config_path: PathBuf,
        launch: LaunchOptions,
        proxy: EventLoopProxy<UserEvent>,
    ) -> Self {
        Self {
            config,
            config_path,
            proxy,
            apps: Vec::new(),
            pending: vec![launch],
            started: false,
            next_window_seq: 1,
            drag: None,
        }
    }

    fn spawn_window(&mut self, event_loop: &ActiveEventLoop, launch: LaunchOptions) {
        let seq = self.next_window_seq;
        self.next_window_seq += 1;
        let mut app = App::new(
            self.config.clone(),
            self.config_path.clone(),
            launch,
            self.proxy.clone(),
            None,
            None,
        );
        app.window_seq = seq;
        app.managed = true;
        if let Err(e) = app.init(event_loop) {
            log::error!("failed to create window: {e:#}");
            return;
        }
        self.apps.push(app);
        self.refresh_registry();
    }

    fn refresh_registry(&self) {
        let mut entries = Vec::new();
        for app in &self.apps {
            let Some(st) = app.state.as_ref() else {
                continue;
            };
            for (idx, id) in app.tabs.iter().enumerate() {
                let (title, cwd) = if *id == app.active_tab {
                    (st.term.title.clone(), st.term.cwd.clone())
                } else {
                    app.inactive_tabs
                        .get(id)
                        .map(|t| (t.term.title.clone(), t.term.cwd.clone()))
                        .unwrap_or_else(|| ("terminal".into(), None))
                };
                entries.push(CubeEntry {
                    tab_id: *id,
                    window_seq: app.window_seq,
                    title,
                    cwd,
                    active: *id == app.active_tab,
                    local_index: idx,
                });
            }
        }
        set_cube_entries(entries);
    }

    fn handle_server_request(&mut self, event_loop: &ActiveEventLoop, line: &str) {
        let mut parts = line.trim().splitn(2, '\t');
        let cmd = parts.next().unwrap_or("").trim();
        let arg = parts.next().unwrap_or("").trim();
        let cwd = if arg.is_empty() {
            None
        } else {
            Some(PathBuf::from(arg))
        };
        match cmd {
            "new-window" => {
                self.spawn_window(
                    event_loop,
                    LaunchOptions {
                        cwd,
                        command: Vec::new(),
                    },
                );
            }
            "new-tab" => {
                if let Some(app) = self.apps.last_mut() {
                    app.new_tab_with_cwd(cwd);
                    if let Some(w) = &app.window {
                        w.request_redraw();
                    }
                } else {
                    self.spawn_window(
                        event_loop,
                        LaunchOptions {
                            cwd,
                            command: Vec::new(),
                        },
                    );
                }
                self.refresh_registry();
            }
            other => log::warn!("unknown server request: {other}"),
        }
    }

    fn activate_global_tab(&mut self, window_seq: u64, tab_id: u64) {
        if let Some(app) = self.apps.iter_mut().find(|a| a.window_seq == window_seq) {
            if app.tabs.contains(&tab_id) {
                app.activate_tab(tab_id);
            }
            if let Some(w) = &app.window {
                w.focus_window();
                w.request_redraw();
            }
        }
    }

    fn close_global_tab(&mut self, window_seq: u64, tab_id: u64) {
        if let Some(app) = self.apps.iter_mut().find(|a| a.window_seq == window_seq) {
            if app.tabs.len() <= 1 {
                if let Some(st) = app.state.as_mut() {
                    st.pty.shutdown();
                }
                app.close_requested = true;
            } else if app.tabs.contains(&tab_id) {
                app.close_tab(tab_id);
            }
        }
    }

    fn focus_global_window(&mut self, window_seq: u64) {
        if let Some(app) = self.apps.iter().find(|a| a.window_seq == window_seq) {
            if let Some(w) = &app.window {
                w.focus_window();
            }
        }
    }

    fn route_pty(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        let tab = match &event {
            UserEvent::PtyOutput(tab, _) => *tab,
            UserEvent::PtyEof(tab) => *tab,
            UserEvent::BackgroundFrame { tab_id, .. } => *tab_id,
            _ => return,
        };
        if let Some(app) = self.apps.iter_mut().find(|a| a.tabs.contains(&tab)) {
            ApplicationHandler::user_event(app, event_loop, event);
        }
    }

    fn window_index_at(&self, x: f32, y: f32) -> Option<usize> {
        for (i, app) in self.apps.iter().enumerate() {
            let Some(w) = app.window.as_ref() else {
                continue;
            };
            let Ok(pos) = w.inner_position() else {
                continue;
            };
            let size = w.inner_size();
            let (px, py) = (pos.x as f32, pos.y as f32);
            if x >= px
                && x < px + size.width as f32
                && y >= py
                && y < py + size.height as f32
            {
                return Some(i);
            }
        }
        None
    }

    fn clear_drag_ui(&mut self) {
        for app in &mut self.apps {
            if let Some(st) = app.state.as_mut() {
                st.drag_ui = None;
                st.drag_target = false;
            }
            app.cube.last_tick = Instant::now();
            if let Some(w) = &app.window {
                w.request_redraw();
            }
        }
    }

    fn tick_global_drag(&mut self, event_loop: &ActiveEventLoop) {
        let Some(drag) = self.drag.clone() else {
            return;
        };
        let Some((sx, sy)) = crate::platform::cursor_screen_pos() else {
            self.drag = None;
            self.clear_drag_ui();
            return;
        };
        let down = crate::platform::left_mouse_down();
        let hovered = self.window_index_at(sx, sy);
        let mut need_redraw: Vec<usize> = Vec::new();
        let now = Instant::now();
        for i in 0..self.apps.len() {
            let seq = self.apps[i].window_seq;
            let is_hovered = hovered == Some(i);
            let local = if is_hovered {
                self.apps[i]
                    .window
                    .as_ref()
                    .and_then(|w| w.inner_position().ok())
                    .map(|p| (sx - p.x as f32, sy - p.y as f32))
            } else {
                None
            };
            if let Some(st) = self.apps[i].state.as_mut() {
                let was_shown = st.drag_ui.is_some();
                match local {
                    Some((lx, ly)) => {
                        if let Some(d) = st.drag_ui.as_mut() {
                            d.cursor = (lx, ly);
                            if let Some(last) = d.last {
                                let dt = now
                                    .saturating_duration_since(last)
                                    .as_secs_f32()
                                    .clamp(0.0, 0.05);
                                d.last = Some(now);
                                let acc = -160.0 * (d.scale - 1.0) - 22.0 * d.scale_vel;
                                d.scale_vel = (d.scale_vel + acc * dt).clamp(-20.0, 20.0);
                                d.scale = (d.scale + d.scale_vel * dt).clamp(0.4, 1.25);
                                let aacc = -110.0 * (d.alpha - 1.0) - 20.0 * d.alpha_vel;
                                d.alpha_vel = (d.alpha_vel + aacc * dt).clamp(-20.0, 20.0);
                                d.alpha = (d.alpha + d.alpha_vel * dt).clamp(0.0, 1.0);
                            } else {
                                d.last = Some(now);
                            }
                        } else {
                            st.drag_ui = Some(DragUi::new(drag.title.clone(), (lx, ly)));
                        }
                    }
                    None => {
                        st.drag_ui = None;
                    }
                }
                let is_target = is_hovered && seq != drag.source_seq;
                let target_changed = st.drag_target != is_target;
                st.drag_target = is_target;
                if was_shown != st.drag_ui.is_some() || target_changed || is_hovered {
                    need_redraw.push(i);
                }
            }
        }
        for i in need_redraw {
            if let Some(w) = &self.apps[i].window {
                w.request_redraw();
            }
        }
        if !down {
            self.finish_global_drag(event_loop, hovered);
            self.drag = None;
            self.clear_drag_ui();
        } else {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                Instant::now() + std::time::Duration::from_millis(16),
            ));
        }
    }

    fn finish_global_drag(&mut self, event_loop: &ActiveEventLoop, hovered: Option<usize>) {
        let Some(drag) = self.drag.clone() else {
            return;
        };
        let Some(src_idx) = self
            .apps
            .iter()
            .position(|a| a.window_seq == drag.source_seq)
        else {
            return;
        };
        match hovered {
            None => {
                let source_single = self
                    .apps
                    .get(src_idx)
                    .map(|a| a.tabs.len() <= 1)
                    .unwrap_or(false);
                if source_single {
                    // Dragging the only tab of an already standalone window out
                    // does not tear off a new window: raise/focus that window.
                    if let Some(app) = self.apps.get(src_idx) {
                        if let Some(w) = &app.window {
                            w.set_minimized(false);
                            w.focus_window();
                            w.request_redraw();
                        }
                    }
                } else {
                    self.spawn_window(
                        event_loop,
                        LaunchOptions {
                            cwd: None,
                            command: Vec::new(),
                        },
                    );
                    let dst_idx = self.apps.len() - 1;
                    self.move_tab_between(src_idx, drag.tab_id, dst_idx, true);
                }
            }
            Some(ti) if ti == src_idx => {
                // Dropped back on the source window: cancel (no move).
            }
            Some(ti) => {
                self.move_tab_between(src_idx, drag.tab_id, ti, false);
            }
        }
        self.refresh_registry();
    }

    fn move_tab_between(&mut self, src_idx: usize, tab_id: u64, dst_idx: usize, tear_off: bool) {
        if src_idx == dst_idx {
            return;
        }
        let dst_seq = self.apps[dst_idx].window_seq;
        let mut src_app = self.apps.remove(src_idx);
        let Some(dst_pos) = self.apps.iter().position(|a| a.window_seq == dst_seq) else {
            self.apps.insert(src_idx.min(self.apps.len()), src_app);
            return;
        };
        let source_single = src_app.tabs.len() <= 1;
        if source_single {
            // Give the source a fresh shell so the dragged tab can be swapped out.
            src_app.new_tab_with_cwd(None);
        }
        let extracted = src_app.take_tab(tab_id);
        let Some(tab) = extracted else {
            self.apps.insert(src_idx.min(self.apps.len()), src_app);
            return;
        };
        if source_single {
            src_app.close_requested = true;
        }
        {
            let dst = &mut self.apps[dst_pos];
            let old_ids = dst.tabs.clone();
            dst.adopt_tab(tab);
            if tear_off {
                for id in old_ids {
                    if id == tab_id {
                        continue;
                    }
                    if dst.tabs.contains(&id) {
                        dst.close_tab(id);
                    }
                }
            }
            if let Some(w) = &dst.window {
                w.focus_window();
                w.request_redraw();
            }
        }
        self.apps.insert(src_idx.min(self.apps.len()), src_app);
    }

    fn reap_closed(&mut self, event_loop: &ActiveEventLoop) {
        let mut i = 0;
        while i < self.apps.len() {
            if self.apps[i].close_requested || self.apps[i].state.is_none() {
                let mut app = self.apps.remove(i);
                ApplicationHandler::exiting(&mut app, event_loop);
            } else {
                i += 1;
            }
        }
        if self.apps.is_empty() && self.pending.is_empty() {
            set_cube_entries(Vec::new());
            event_loop.exit();
        } else {
            self.refresh_registry();
        }
    }
}

impl ApplicationHandler<UserEvent> for Manager {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.started {
            return;
        }
        self.started = true;
        let pending = std::mem::take(&mut self.pending);
        for launch in pending {
            self.spawn_window(event_loop, launch);
        }
        if self.apps.is_empty() {
            event_loop.exit();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let mut handled = false;
        if let Some(i) = self
            .apps
            .iter()
            .position(|a| a.window.as_ref().map(|w| w.id()) == Some(window_id))
        {
            let app = &mut self.apps[i];
            if matches!(event, WindowEvent::CloseRequested) {
                if let Some(st) = app.state.as_mut() {
                    st.pty.shutdown();
                }
                app.close_requested = true;
            } else {
                ApplicationHandler::window_event(app, event_loop, window_id, event);
            }
            handled = true;
        }
        if handled {
            self.reap_closed(event_loop);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ServerRequest(line) => {
                self.handle_server_request(event_loop, &line);
                self.refresh_registry();
            }
            UserEvent::CubeActivate { window_seq, tab_id } => {
                self.activate_global_tab(window_seq, tab_id);
            }
            UserEvent::CloseTabGlobal { window_seq, tab_id } => {
                self.close_global_tab(window_seq, tab_id);
                self.refresh_registry();
            }
            UserEvent::FocusWindow { window_seq } => {
                self.focus_global_window(window_seq);
            }
            UserEvent::DragStart {
                window_seq,
                tab_id,
                title,
            } => {
                self.drag = Some(GlobalDrag {
                    source_seq: window_seq,
                    tab_id,
                    title,
                });
            }
            UserEvent::PtyOutput(..)
            | UserEvent::PtyEof(..)
            | UserEvent::BackgroundFrame { .. } => {
                self.route_pty(event_loop, event);
            }
            UserEvent::Kitty(data) => {
                let idx = self
                    .apps
                    .iter()
                    .position(|a| a.state.as_ref().map(|s| s.focused).unwrap_or(false))
                    .unwrap_or(0);
                if let Some(app) = self.apps.get_mut(idx) {
                    ApplicationHandler::user_event(app, event_loop, UserEvent::Kitty(data));
                }
            }
            UserEvent::Shader(data) => {
                let idx = self
                    .apps
                    .iter()
                    .position(|a| a.state.as_ref().map(|s| s.focused).unwrap_or(false))
                    .unwrap_or(0);
                if let Some(app) = self.apps.get_mut(idx) {
                    ApplicationHandler::user_event(app, event_loop, UserEvent::Shader(data));
                }
            }
            other => {
                // Extension install completions, wakeups and other broadcasts.
                for app in &mut self.apps {
                    ApplicationHandler::user_event(app, event_loop, other.clone());
                }
            }
        }
        self.reap_closed(event_loop);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        for app in &mut self.apps {
            ApplicationHandler::about_to_wait(app, event_loop);
        }
        self.tick_global_drag(event_loop);
        self.reap_closed(event_loop);
        self.refresh_registry();
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        for app in &mut self.apps {
            ApplicationHandler::exiting(app, event_loop);
        }
        self.apps.clear();
        self.refresh_registry();
    }
}
