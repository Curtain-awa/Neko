//! Neko-specific overlays: Panel / SSH manager and Command palette, plus the
//! cross-window tab drag ghost and the New Year 2027 Easter egg.
//!
//! SPDX-License-Identifier: MPL-2.0

use super::input::{is_named, key_char_lower};
use super::render::ui_text_width;
use super::*;
use crate::keybindings::KeyAction;
use crate::renderer::{lin_rgba, Frame, UiInstance};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{Key as WinitKey, NamedKey};

impl App {
    /// Handle keys while the Panel or Command palette is open. Returns true
    /// when the overlay consumed the event.
    pub(super) fn handle_neko_overlay_key(&mut self, event: &KeyEvent, now: Instant) -> bool {
        if event.state != ElementState::Pressed {
            return false;
        }
        let logical = &event.logical_key;
        if self
            .state
            .as_ref()
            .is_some_and(|s| s.cmd_palette.is_some())
        {
            self.handle_cmd_palette_key(event, now);
            return true;
        }
        if self.state.as_ref().is_some_and(|s| s.panel.is_some()) {
            self.handle_panel_key(logical, now);
            return true;
        }
        false
    }

    pub(super) fn toggle_panel(&mut self, _now: Instant) {
        let Some(st) = self.state.as_mut() else {
            return;
        };
        if st.panel.is_some() {
            st.panel = None;
        } else {
            st.panel = Some(PanelState { selected: 0 });
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    pub(super) fn open_ssh_profile(&mut self, p: crate::config::SshProfile) {
        let dest = match &p.user {
            Some(u) if !u.trim().is_empty() => format!("{}@{}", u.trim(), p.host.trim()),
            _ => p.host.trim().to_string(),
        };
        if dest.is_empty() {
            return;
        }
        let mut cmd = vec!["ssh".to_string()];
        if let Some(port) = p.port {
            cmd.push("-p".into());
            cmd.push(port.to_string());
        }
        if let Some(id) = &p.identity {
            if !id.trim().is_empty() {
                cmd.push("-i".into());
                cmd.push(id.clone());
            }
        }
        cmd.push(dest.clone());
        let title = if p.name.trim().is_empty() {
            dest
        } else {
            p.name.clone()
        };
        self.new_tab_with_command(Some(title), None, Some(cmd));
    }

    fn activate_panel_selected(&mut self, _now: Instant) {
        let entries = panel_entries(&self.config);
        let Some(sel) = self
            .state
            .as_ref()
            .and_then(|st| st.panel.as_ref().map(|p| p.selected))
        else {
            return;
        };
        let Some(entry) = entries.get(sel).cloned() else {
            return;
        };
        if let Some(st) = self.state.as_mut() {
            st.panel = None;
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        match entry {
            PanelEntry::Tab {
                window_seq,
                tab_id,
                ..
            } => {
                if window_seq == self.window_seq {
                    if self.tabs.contains(&tab_id) {
                        self.activate_tab(tab_id);
                        if let Some(w) = &self.window {
                            w.focus_window();
                        }
                    }
                } else {
                    let _ = self
                        .proxy
                        .send_event(UserEvent::CubeActivate { window_seq, tab_id });
                }
            }
            PanelEntry::Ssh { idx, .. } => {
                if let Some(profile) = self.config.ssh.profiles.get(idx).cloned() {
                    self.open_ssh_profile(profile);
                }
            }
        }
    }

    fn close_panel_selected(&mut self) {
        let entries = panel_entries(&self.config);
        let Some(sel) = self
            .state
            .as_ref()
            .and_then(|st| st.panel.as_ref().map(|p| p.selected))
        else {
            return;
        };
        let Some(entry) = entries.get(sel).cloned() else {
            return;
        };
        if let PanelEntry::Tab {
            window_seq, tab_id, ..
        } = entry
        {
            if window_seq == self.window_seq {
                if self.tabs.contains(&tab_id) {
                    if self.tabs.len() <= 1 {
                        self.close_tab(tab_id);
                    } else {
                        self.close_tab(tab_id);
                    }
                    let n = panel_entries(&self.config).len();
                    if let Some(st) = self.state.as_mut() {
                        if let Some(p) = st.panel.as_mut() {
                            if n > 0 && p.selected >= n {
                                p.selected = n - 1;
                            }
                        }
                    }
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                }
            } else {
                let _ = self
                    .proxy
                    .send_event(UserEvent::CloseTabGlobal { window_seq, tab_id });
            }
        }
    }

    pub(super) fn handle_panel_key(&mut self, logical: &WinitKey, now: Instant) {
        let entries = panel_entries(&self.config);
        let n = entries.len();
        let mods = self.state.as_ref().map(|s| s.mods).unwrap_or_default();
        let close_hit = self
            .config
            .keybindings
            .action_for(mods, &key_name_for(logical), true)
            .is_some_and(|a| matches!(a, KeyAction::Panel));
        if is_named(logical, NamedKey::Escape) || close_hit || key_char_lower(logical) == Some('q') {
            if let Some(st) = self.state.as_mut() {
                st.panel = None;
            }
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return;
        }
        if is_named(logical, NamedKey::ArrowUp) || is_named(logical, NamedKey::ArrowDown) {
            let d = if is_named(logical, NamedKey::ArrowUp) {
                -1isize
            } else {
                1isize
            };
            if n > 0 {
                if let Some(st) = self.state.as_mut() {
                    if let Some(p) = st.panel.as_mut() {
                        p.selected = ((p.selected as isize + d).rem_euclid(n as isize)) as usize;
                    }
                }
            }
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return;
        }
        if is_named(logical, NamedKey::Enter) {
            self.activate_panel_selected(now);
            return;
        }
        if key_char_lower(logical) == Some('n') {
            if let Some(st) = self.state.as_mut() {
                st.panel = None;
            }
            if let Some(id) = self.create_tab() {
                self.activate_tab(id);
            }
            return;
        }
        if key_char_lower(logical) == Some('x') {
            self.close_panel_selected();
        }
    }

    pub(super) fn toggle_cmd_palette(&mut self, _now: Instant) {
        let Some(st) = self.state.as_mut() else {
            return;
        };
        if st.cmd_palette.is_some() {
            st.cmd_palette = None;
        } else {
            st.cmd_palette = Some(CmdPalette::default());
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn handle_cmd_palette_key(&mut self, event: &KeyEvent, now: Instant) {
        let logical = &event.logical_key;
        if is_named(logical, NamedKey::Escape) {
            if let Some(st) = self.state.as_mut() {
                st.cmd_palette = None;
            }
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return;
        }
        if is_named(logical, NamedKey::Backspace) {
            if let Some(st) = self.state.as_mut() {
                if let Some(p) = st.cmd_palette.as_mut() {
                    p.input.pop();
                }
            }
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return;
        }
        if is_named(logical, NamedKey::Tab) {
            self.complete_cmd_palette();
            return;
        }
        if is_named(logical, NamedKey::Enter) {
            self.execute_cmd_palette(now);
            return;
        }
        if let Some(text) = &event.text {
            let mut changed = false;
            if let Some(st) = self.state.as_mut() {
                if let Some(p) = st.cmd_palette.as_mut() {
                    for ch in text.chars() {
                        if !ch.is_control() && p.input.len() < 200 {
                            p.input.push(ch);
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
        }
    }

    fn complete_cmd_palette(&mut self) {
        let Some(input) = self
            .state
            .as_ref()
            .and_then(|s| s.cmd_palette.as_ref().map(|p| p.input.trim().to_string()))
        else {
            return;
        };
        let names: Vec<&str> = CUSTOM_COMMANDS.iter().map(|(n, _)| *n).collect();
        let matches: Vec<&str> = names
            .iter()
            .copied()
            .filter(|n| n.starts_with(input.as_str()))
            .collect();
        if matches.is_empty() {
            if let Some(st) = self.state.as_mut() {
                if let Some(p) = st.cmd_palette.as_mut() {
                    p.output = vec!["无匹配命令。输入 help neko 查看全部命令。".into()];
                }
            }
        } else {
            let next = if let Some(pos) = matches.iter().position(|m| *m == input) {
                matches[(pos + 1) % matches.len()]
            } else {
                matches[0]
            };
            if let Some(st) = self.state.as_mut() {
                if let Some(p) = st.cmd_palette.as_mut() {
                    p.input = next.to_string();
                    p.output = vec![format!("候选: {}", matches.join("   "))];
                }
            }
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn set_palette_output(&mut self, lines: Vec<String>) {
        if let Some(st) = self.state.as_mut() {
            if let Some(p) = st.cmd_palette.as_mut() {
                p.output = lines;
            }
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn execute_cmd_palette(&mut self, _now: Instant) {
        let Some(input) = self
            .state
            .as_ref()
            .and_then(|s| s.cmd_palette.as_ref().map(|p| p.input.trim().to_string()))
        else {
            return;
        };
        match input.as_str() {
            "help neko" | "help" => self.set_palette_output(command_help_lines()),
            "setting neko" => {
                let ok = crate::apply_integration(true);
                self.set_palette_output(vec![if ok {
                    "已启用拦截集成：Win+R/开始菜单 cmd、右键“在 Neko 中打开”、经典右键菜单（重启资源管理器后完全生效）。".into()
                } else {
                    "启用失败：当前仅支持 Windows，或注册表写入失败。".into()
                }]);
            }
            "setting neko off" => {
                let ok = crate::apply_integration(false);
                self.set_palette_output(vec![if ok {
                    "已关闭拦截集成并撤销相关 HKCU 项（重新打开资源管理器后生效）。".into()
                } else {
                    "关闭失败：当前仅支持 Windows。".into()
                }]);
            }
            "new-tab" => {
                if let Some(st) = self.state.as_mut() {
                    st.cmd_palette = None;
                }
                if let Some(id) = self.create_tab() {
                    self.activate_tab(id);
                }
            }
            "new-window" => {
                if let Some(st) = self.state.as_mut() {
                    st.cmd_palette = None;
                }
                let _ = self
                    .proxy
                    .send_event(UserEvent::ServerRequest("new-window\t".into()));
            }
            "close-tab" => {
                if let Some(st) = self.state.as_mut() {
                    st.cmd_palette = None;
                }
                let id = self.active_tab;
                self.close_tab(id);
            }
            "happy-new-year" | "元旦快乐" => {
                let mut lines = vec!["🎉 元旦快乐 2027 · Happy New Year 2027 🎉".to_string()];
                lines.extend(new_year_art());
                self.set_palette_output(lines);
            }
            _ => self.set_palette_output(vec!["未知命令。输入 help neko 查看全部命令。".into()]),
        }
    }
}

impl App {
    /// Toggle the global multi-window overview. Returns false when only the
    /// local window has tabs (dev's own stack/cube overview is used then).
    pub(super) fn toggle_global_cube(&mut self) -> bool {
        if self
            .state
            .as_ref()
            .is_some_and(|s| s.neko_cube.is_some())
        {
            if let Some(st) = self.state.as_mut() {
                st.neko_cube = None;
                st.neko_cube_chips.clear();
            }
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return true;
        }
        let entries = cube_entries();
        let remote = entries.iter().any(|e| e.window_seq != self.window_seq);
        if !remote {
            return false;
        }
        let sel = entries
            .iter()
            .position(|e| e.window_seq == self.window_seq && e.tab_id == self.active_tab)
            .unwrap_or(0);
        if let Some(st) = self.state.as_mut() {
            st.neko_cube = Some(sel);
            st.neko_cube_chips.clear();
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        true
    }

    pub(super) fn handle_neko_cube_key(&mut self, event: &KeyEvent, now: Instant) -> bool {
        let open = self
            .state
            .as_ref()
            .is_some_and(|s| s.neko_cube.is_some());
        if !open {
            return false;
        }
        if event.state != ElementState::Pressed {
            return true;
        }
        let entries = cube_entries();
        let n = entries.len();
        if n == 0 {
            if let Some(st) = self.state.as_mut() {
                st.neko_cube = None;
            }
            return true;
        }
        let logical = &event.logical_key;
        let mods = self.state.as_ref().map(|s| s.mods).unwrap_or_default();
        let overview_hit = self
            .config
            .keybindings
            .action_for(mods, &key_name_for(logical), true)
            .is_some_and(|a| matches!(a, KeyAction::Overview));
        if is_named(logical, NamedKey::Escape) || overview_hit || key_char_lower(logical) == Some('q') {
            if let Some(st) = self.state.as_mut() {
                st.neko_cube = None;
                st.neko_cube_chips.clear();
            }
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return true;
        }
        let cur = self
            .state
            .as_ref()
            .and_then(|s| s.neko_cube)
            .unwrap_or(0)
            .min(n - 1);
        let step = |d: isize, cur: usize| -> usize {
            ((cur as isize + d).rem_euclid(n as isize)) as usize
        };
        let mut selected = cur;
        if is_named(logical, NamedKey::ArrowLeft) || is_named(logical, NamedKey::ArrowUp) {
            selected = step(-1, cur);
        } else if is_named(logical, NamedKey::ArrowRight) || is_named(logical, NamedKey::ArrowDown) {
            selected = step(1, cur);
        }
        if let Some(st) = self.state.as_mut() {
            st.neko_cube = Some(selected);
        }
        if is_named(logical, NamedKey::Enter) {
            let Some(entry) = entries.get(selected).cloned() else {
                return true;
            };
            if let Some(st) = self.state.as_mut() {
                st.neko_cube = None;
                st.neko_cube_chips.clear();
            }
            if entry.window_seq == self.window_seq {
                if self.tabs.contains(&entry.tab_id) {
                    self.activate_tab(entry.tab_id);
                }
                if let Some(w) = &self.window {
                    w.focus_window();
                    w.request_redraw();
                }
            } else {
                let _ = self.proxy.send_event(UserEvent::CubeActivate {
                    window_seq: entry.window_seq,
                    tab_id: entry.tab_id,
                });
            }
            return true;
        }
        if key_char_lower(logical) == Some('n') {
            if let Some(st) = self.state.as_mut() {
                st.neko_cube = None;
                st.neko_cube_chips.clear();
            }
            if let Some(id) = self.create_tab() {
                self.activate_tab(id);
            }
            return true;
        }
        if matches!(
            key_char_lower(logical),
            Some('x') | Some('d')
        ) || is_named(logical, NamedKey::Delete)
            || is_named(logical, NamedKey::Backspace)
        {
            let Some(entry) = entries.get(selected).cloned() else {
                return true;
            };
            if let Some(st) = self.state.as_mut() {
                st.neko_cube = None;
                st.neko_cube_chips.clear();
            }
            if entry.window_seq == self.window_seq {
                self.close_tab(entry.tab_id);
            } else {
                let _ = self.proxy.send_event(UserEvent::CloseTabGlobal {
                    window_seq: entry.window_seq,
                    tab_id: entry.tab_id,
                });
            }
            let _ = now;
            return true;
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        true
    }

}

/// Map a winit logical key to the key-name form used by keybindings.
fn key_name_for(logical: &WinitKey) -> String {
    match logical {
        WinitKey::Named(NamedKey::Escape) => "escape".into(),
        WinitKey::Named(NamedKey::Tab) => "tab".into(),
        WinitKey::Named(NamedKey::Enter) => "enter".into(),
        WinitKey::Character(s) => s.to_ascii_lowercase(),
        other => format!("{other:?}").to_ascii_lowercase(),
    }
}

/// Draw the Neko overlays into the full-window overlay buffers (drawn after
/// the terminal scene and cube, never clipped by the terminal scissor).
pub(super) fn render_neko_overlays(
    st: &mut State,
    cfg: &Config,
    frame: &mut Frame,
    window_seq: u64,
) {
    let theme = st.term.theme.clone();
    let w = st.renderer.size().0 as f32;
    let h = st.renderer.size().1 as f32;
    let cw = st.font.cell_w;
    let ch = st.font.cell_h;

    // ---- Panel / SSH session manager overlay ----
    if st.panel.is_some() {
        let entries = panel_entries(cfg);
        let sel = st.panel.as_ref().map(|p| p.selected).unwrap_or(0);
        frame
            .cube_ui
            .push(UiInstance::rect(0.0, 0.0, w, h, lin_rgba(0x000000, 0.35)));
        let show_rows = entries.len().clamp(1, 16);
        let pad = (cw * 1.6).max(12.0);
        let row_h = ch * 1.45;
        let panel_w = (w * 0.64).clamp(cw * 40.0, (w - 40.0).max(cw * 40.0));
        let panel_h = ch * 2.6 + row_h * show_rows as f32 + ch * 1.4;
        let px = (w - panel_w) * 0.5;
        let py = ((h - panel_h) * 0.5).max(8.0);
        let radius = (ch * 0.7).min(14.0);
        frame.cube_ui.push(UiInstance::rounded(
            px + 2.0,
            py + 4.0,
            panel_w,
            panel_h,
            radius,
            lin_rgba(0x000000, 0.35),
        ));
        frame.cube_ui.push(UiInstance::rounded(
            px,
            py,
            panel_w,
            panel_h,
            radius,
            lin_rgba(theme.overlay_surface, 0.97),
        ));
        frame.cube_ui.push(UiInstance::border(
            px,
            py,
            panel_w,
            panel_h,
            radius,
            1.5,
            lin_rgba(theme.accent, 0.8),
        ));
        let title = format!("Panel · 会话与 SSH（{} 项）", entries.len());
        let base_title = py + pad * 0.5 + st.font.baseline;
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            px + pad,
            base_title,
            &title,
            lin_rgba(theme.accent, 0.98),
            true,
            false,
        );
        if entries.is_empty() {
            let hint = "暂无标签或 SSH 配置；请在 rsko.toml 的 [[ssh.profiles]] 添加主机";
            let base = py + ch * 2.2 + st.font.baseline;
            st.renderer.push_ui_text(
                &mut st.font,
                &mut frame.cube_glyphs,
                px + pad,
                base,
                hint,
                lin_rgba(theme.muted, 0.95),
                false,
                false,
            );
        }
        let start = if sel >= 16 { sel + 1 - 16 } else { 0 };
        for (vis, entry) in entries.iter().skip(start).take(16).enumerate() {
            let idx = start + vis;
            let is_sel = idx == sel;
            let ry = py + ch * 1.9 + vis as f32 * row_h;
            if is_sel {
                frame.cube_ui.push(UiInstance::rounded(
                    px + pad * 0.5,
                    ry,
                    panel_w - pad,
                    row_h * 0.92,
                    ch * 0.4,
                    lin_rgba(theme.accent, 0.28),
                ));
            }
            let row_text = match entry {
                PanelEntry::Tab {
                    window_seq: seq,
                    title,
                    ..
                } => {
                    let mark = if *seq == window_seq { "●" } else { "○" };
                    format!("{}  标签  {}", mark, title)
                }
                PanelEntry::Ssh { idx, label } => {
                    let host = cfg
                        .ssh
                        .profiles
                        .get(*idx)
                        .map(|p| p.host.clone())
                        .unwrap_or_default();
                    format!("⇄  SSH   {}  ({})", label, host)
                }
            };
            let base = ry + (row_h * 0.92 - ch) * 0.5 + st.font.baseline;
            st.renderer.push_ui_text(
                &mut st.font,
                &mut frame.cube_glyphs,
                px + pad + cw,
                base,
                &row_text,
                lin_rgba(
                    if is_sel {
                        theme.foreground
                    } else {
                        theme.muted
                    },
                    0.97,
                ),
                is_sel,
                false,
            );
        }
        let foot = "↑↓ 选择   Enter 切换/连接   N 新建标签   X 关闭选中标签   Esc 返回";
        let base_foot = py + panel_h - pad * 0.6;
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            px + pad,
            base_foot,
            foot,
            lin_rgba(theme.muted, 0.92),
            false,
            false,
        );
    }

    // ---- Command palette overlay ----
    if let Some(p) = st.cmd_palette.as_ref() {
        let pad = (cw * 1.5).max(12.0);
        let extra = if crate::app::new_year_2027_active() { 1 } else { 0 };
        let lines = (p.output.len() + extra).min(11);
        let panel_w = (w * 0.72).clamp(cw * 40.0, (w - 32.0).max(cw * 40.0));
        let panel_h = ch * (2.4 + lines as f32 + 1.6) + pad;
        let x = (w - panel_w) * 0.5;
        let y = (h * 0.2).max(8.0);
        let radius = (ch * 0.6).min(12.0);
        frame.cube_ui.push(UiInstance::rounded(
            x + 2.0,
            y + 4.0,
            panel_w,
            panel_h,
            radius,
            lin_rgba(0x000000, 0.35),
        ));
        frame.cube_ui.push(UiInstance::rounded(
            x,
            y,
            panel_w,
            panel_h,
            radius,
            lin_rgba(theme.overlay_surface, 0.97),
        ));
        frame.cube_ui.push(UiInstance::border(
            x,
            y,
            panel_w,
            panel_h,
            radius,
            1.5,
            lin_rgba(theme.accent, 0.8),
        ));
        let prompt_text = format!("> {}", p.input);
        let mut baseline = y + pad * 0.4 + st.font.baseline;
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            x + pad,
            baseline,
            &prompt_text,
            lin_rgba(theme.foreground, 0.98),
            false,
            false,
        );
        let tw = ui_text_width(&st.font, &prompt_text);
        frame.cube_ui.push(UiInstance::rect(
            x + pad + tw + 1.0,
            baseline - st.font.baseline * 0.95,
            2.0,
            ch,
            lin_rgba(theme.accent, 0.95),
        ));
        let hint = "Tab 补全   Enter 执行   Esc 关闭   （输入 help neko 查看命令）";
        baseline += ch * 1.1;
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            x + pad,
            baseline,
            hint,
            lin_rgba(theme.muted, 0.9),
            false,
            false,
        );
        if crate::app::new_year_2027_active() {
            baseline += ch * 1.1;
            st.renderer.push_ui_text(
                &mut st.font,
                &mut frame.cube_glyphs,
                x + pad,
                baseline,
                "🎉 元旦快乐 2027 · Happy New Year 2027 🎉",
                lin_rgba(theme.accent, 0.98),
                true,
                false,
            );
        }
        for line in p.output.iter().take(10) {
            baseline += ch * 1.15;
            let s: String = line.chars().take(100).collect();
            st.renderer.push_ui_text(
                &mut st.font,
                &mut frame.cube_glyphs,
                x + pad,
                baseline,
                &s,
                lin_rgba(theme.foreground, 0.95),
                false,
                false,
            );
        }
    }

    // ---- Cross-window drag ghost ----
    if let Some(d) = st.drag_ui.as_ref() {
        let ga = d.alpha.clamp(0.0, 1.0);
        if ga > 0.01 {
            let gw = (w * 0.32).clamp(cw * 16.0, w * 0.6);
            let gh = ch * 3.4;
            let gs = d.scale.clamp(0.2, 1.4);
            let gwr = gw * gs;
            let ghr = gh * gs;
            let gx = (d.cursor.0 - gwr * 0.5).clamp(4.0, (w - gwr - 4.0).max(4.0));
            let gy = (d.cursor.1 - ghr * 0.5).clamp(4.0, (h - ghr - 4.0).max(4.0));
            let radius = (ch * 0.8).min(14.0);
            frame.cube_ui.push(UiInstance::rounded(
                gx + 3.0,
                gy + 5.0,
                gwr,
                ghr,
                radius,
                lin_rgba(0x000000, 0.35 * ga),
            ));
            frame.cube_ui.push(UiInstance::rounded(
                gx,
                gy,
                gwr,
                ghr,
                radius,
                lin_rgba(theme.overlay_surface, 0.86 * ga),
            ));
            frame.cube_ui.push(UiInstance::border(
                gx,
                gy,
                gwr,
                ghr,
                radius,
                1.6,
                lin_rgba(theme.accent, 0.9 * ga),
            ));
            let mut title: String = d.title.chars().take(28).collect();
            if d.title.chars().count() > 28 {
                title.push('…');
            }
            let tw = ui_text_width(&st.font, &title);
            let baseline = gy + ghr * 0.5 + st.font.baseline * 0.5;
            st.renderer.push_ui_text(
                &mut st.font,
                &mut frame.cube_glyphs,
                gx + (gwr - tw).max(0.0) * 0.5,
                baseline,
                &title,
                lin_rgba(theme.foreground, 0.97 * ga),
                true,
                false,
            );
            let sub = "松开到目标窗口 = 移动标签，拖到窗口外 = 新窗口";
            let sw = ui_text_width(&st.font, sub);
            st.renderer.push_ui_text(
                &mut st.font,
                &mut frame.cube_glyphs,
                gx + (gwr - sw).max(0.0) * 0.5,
                baseline + ch * 1.05,
                sub,
                lin_rgba(theme.muted, 0.92 * ga),
                false,
                false,
            );
        }
    }
    if st.drag_target {
        frame.cube_ui.push(UiInstance::border(
            4.0,
            4.0,
            w - 8.0,
            h - 8.0,
            ch * 0.7,
            3.0,
            lin_rgba(theme.accent, 0.95),
        ));
        frame.cube_ui.push(UiInstance::glow(
            4.0,
            4.0,
            w - 8.0,
            h - 8.0,
            ch * 0.7,
            lin_rgba(theme.accent, 0.35),
            16.0,
        ));
        let tip = "松开以移动标签到这里";
        let tw = ui_text_width(&st.font, tip);
        let base = ch * 2.2 + st.font.baseline;
        let tx = (w - tw) * 0.5;
        frame.cube_ui.push(UiInstance::rounded(
            tx - cw,
            base - st.font.baseline - 5.0,
            tw + cw * 2.0,
            ch + 12.0,
            ch * 0.5,
            lin_rgba(theme.overlay_surface, 0.9),
        ));
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            tx,
            base,
            tip,
            lin_rgba(theme.foreground, 0.97),
            false,
            false,
        );
    }
}

/// Draw the Neko global multi-window overview (all windows' tabs as cards).
pub(super) fn render_neko_cube_overlay(
    st: &mut State,
    cfg: &Config,
    frame: &mut Frame,
    window_seq: u64,
) {
    st.neko_cube_chips.clear();
    let Some(sel) = st.neko_cube else {
        return;
    };
    let entries = cube_entries();
    if entries.is_empty() {
        return;
    }
    let theme = st.term.theme.clone();
    let w = st.renderer.size().0 as f32;
    let h = st.renderer.size().1 as f32;
    let cw = st.font.cell_w;
    let ch = st.font.cell_h;
    let baseline = st.font.baseline;
    let scale = st.scale_factor.clamp(0.75, 2.5);
    let sel = sel.min(entries.len() - 1);
    frame
        .cube_ui
        .push(UiInstance::rect(0.0, 0.0, w, h, lin_rgba(0x000000, 0.55)));
    let panel_w = (w - 40.0 * scale).clamp(cw * 30.0, 1280.0 * scale).min(w - 16.0);
    let panel_h = (h - 60.0 * scale).clamp(ch * 12.0, h - 16.0);
    let px = ((w - panel_w) * 0.5).max(0.0);
    let py = ((h - panel_h) * 0.5).max(0.0);
    let radius = 14.0 * scale;
    frame.cube_ui.push(UiInstance::glow(
        px,
        py,
        panel_w,
        panel_h,
        radius,
        lin_rgba(0x000000, 0.45),
        24.0 * scale,
    ));
    frame.cube_ui.push(UiInstance::rounded(
        px,
        py,
        panel_w,
        panel_h,
        radius,
        lin_rgba(theme.overlay_surface, 0.97),
    ));
    frame.cube_ui.push(UiInstance::border(
        px,
        py,
        panel_w,
        panel_h,
        radius,
        1.5,
        lin_rgba(theme.accent, 0.85),
    ));
    let pad = (cw * 1.6).max(14.0 * scale);
    let title = format!(
        "Neko 全局概览 · 所有窗口标签（{} 项）   Enter 切换 · N 新建 · X 关闭 · 拖拽卡片到其他窗口",
        entries.len()
    );
    st.renderer.push_ui_text(
        &mut st.font,
        &mut frame.cube_glyphs,
        px + pad,
        py + pad * 0.6 + baseline,
        &title,
        lin_rgba(theme.accent, 0.98),
        true,
        false,
    );
    if crate::app::new_year_2027_active() {
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            px + pad,
            py + pad * 0.6 + ch * 1.2 + baseline,
            "🎉 元旦快乐 2027 · Happy New Year 2027 🎉",
            lin_rgba(theme.accent, 0.95),
            true,
            false,
        );
    }
    // Show at most 20 cards around the selection.
    let max_cards = 20usize;
    let start = if sel >= max_cards { sel + 1 - max_cards } else { 0 };
    let visible: Vec<(usize, &CubeEntry)> = entries
        .iter()
        .enumerate()
        .skip(start)
        .take(max_cards)
        .collect();
    let cols = if panel_w >= cw * 70.0 { 4usize } else { 3usize };
    let rows = visible.len().div_ceil(cols).max(1);
    let grid_top = py + ch * 2.6;
    let grid_bottom = py + panel_h - ch * 1.6;
    let gap = (8.0 * scale).max(6.0);
    let card_w = (panel_w - 2.0 * pad - gap * (cols as f32 - 1.0)) / cols as f32;
    let card_h = ((grid_bottom - grid_top) - gap * (rows as f32 - 1.0)) / rows as f32;
    let card_h = card_h.max(ch * 2.2);
    for (vis, (idx, entry)) in visible.iter().enumerate() {
        let col = vis % cols;
        let row = vis / cols;
        let x = px + pad + col as f32 * (card_w + gap);
        let y = grid_top + row as f32 * (card_h + gap);
        if y + card_h > py + panel_h {
            break;
        }
        let is_sel = *idx == sel;
        let is_local = entry.window_seq == window_seq;
        frame.cube_ui.push(UiInstance::rounded(
            x,
            y,
            card_w,
            card_h,
            ch * 0.5,
            lin_rgba(
                if is_sel { theme.accent } else { theme.background },
                if is_sel { 0.30 } else { 0.72 },
            ),
        ));
        frame.cube_ui.push(UiInstance::border(
            x,
            y,
            card_w,
            card_h,
            ch * 0.5,
            if is_sel { 2.0 } else { 1.0 },
            lin_rgba(
                if is_sel { theme.accent } else { theme.muted },
                if is_sel { 0.95 } else { 0.45 },
            ),
        ));
        let badge = if is_local {
            format!("本窗口 · 标签 {}", entry.local_index + 1)
        } else {
            format!("窗口 {} · 标签 {}", entry.window_seq, entry.local_index + 1)
        };
        let max_cells = ((card_w - cw) / cw).floor().max(4.0) as usize;
        let title_line: String = entry.title.chars().take(max_cells).collect();
        let title_line = if title_line.trim().is_empty() {
            "terminal".to_string()
        } else {
            title_line
        };
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            x + cw * 0.6,
            y + ch * 0.55 + baseline,
            &badge.chars().take(max_cells).collect::<String>(),
            lin_rgba(if is_sel { theme.accent } else { theme.muted }, 0.95),
            false,
            false,
        );
        st.renderer.push_ui_text(
            &mut st.font,
            &mut frame.cube_glyphs,
            x + cw * 0.6,
            y + ch * 1.6 + baseline,
            &title_line,
            lin_rgba(theme.foreground, 0.98),
            true,
            false,
        );
        if card_h > ch * 3.2 {
            if let Some(cwd) = entry.cwd.as_deref() {
                let cwd_line: String = cwd.chars().rev().take(max_cells).collect::<String>()
                    .chars().rev().collect();
                st.renderer.push_ui_text(
                    &mut st.font,
                    &mut frame.cube_glyphs,
                    x + cw * 0.6,
                    y + ch * 2.5 + baseline,
                    &cwd_line,
                    lin_rgba(theme.muted, 0.9),
                    false,
                    false,
                );
            }
        }
        st.neko_cube_chips.push(NekoCubeChip {
            window_seq: entry.window_seq,
            tab_id: entry.tab_id,
            title: entry.title.clone(),
            rect: [x, y, card_w, card_h],
        });
    }
    let foot = "←→↑↓ 选择   Enter 切换   拖拽卡片 = 移动/撕出窗口   N 新建   X 关闭   Esc 返回";
    st.renderer.push_ui_text(
        &mut st.font,
        &mut frame.cube_glyphs,
        px + pad,
        py + panel_h - pad * 0.6,
        foot,
        lin_rgba(theme.muted, 0.92),
        false,
        false,
    );
    let _ = cfg;
}
