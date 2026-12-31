//! Colors, packed cell color encoding, and the built-in Kitty default theme.
//!
//! SPDX-License-Identifier: MPL-2.0

use anyhow::{anyhow, bail, Context, Result};

use crate::config::ColorsConfig;

// Packed color representation used by grid cells (4 bytes):
//   0xFF______  true color, low 24 bits are 0xRRGGBB
//   0xFE______  indexed palette color, low 8 bits are the palette index
//   0xFD000000  default foreground
//   0xFC000000  default background
pub const COLOR_RGB_TAG: u32 = 0xFF00_0000;
pub const COLOR_IDX_TAG: u32 = 0xFE00_0000;
pub const COLOR_DEFAULT_FG: u32 = 0xFD00_0000;
pub const COLOR_DEFAULT_BG: u32 = 0xFC00_0000;

#[inline]
pub const fn pack_rgb(rgb: u32) -> u32 {
    COLOR_RGB_TAG | (rgb & 0x00FF_FFFF)
}

#[inline]
pub const fn pack_indexed(idx: u8) -> u32 {
    COLOR_IDX_TAG | idx as u32
}

/// Kitty default color scheme ("Kitty" theme), MIT licensed (kovidgoyal/kitty).
pub const KITTY_PALETTE: [u32; 16] = [
    0x000000, // black
    0xcc0403, // red
    0x19cb00, // green
    0xcecb00, // yellow
    0x0d73cc, // blue
    0xcb1ed1, // magenta
    0x0dcdcd, // cyan
    0xdddddd, // white
    0x767676, // bright black
    0xf2201f, // bright red
    0x23fd00, // bright green
    0xfffd00, // bright yellow
    0x1a8fff, // bright blue
    0xfd28ff, // bright magenta
    0x14ffff, // bright cyan
    0xffffff, // bright white
];

fn mix_rgb(a: u32, b: u32, f: f32) -> u32 {
    let f = f.clamp(0.0, 1.0);
    let ch = |s: u32| (((a >> s) & 0xff) as f32 * (1.0 - f) + ((b >> s) & 0xff) as f32 * f) as u32;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub background: u32,
    pub foreground: u32,
    pub cursor: u32,
    pub cursor_text: u32,
    pub selection_bg: u32,
    pub selection_fg: u32,
    pub match_bg: u32,
    pub match_fg: u32,
    pub current_match_bg: u32,
    pub current_match_fg: u32,
    pub overlay_surface: u32,
    pub overlay_border: u32,
    pub muted: u32,
    pub accent: u32,
    pub palette: [u32; 256],
}

impl Default for Theme {
    fn default() -> Self {
        Self::kitty_default()
    }
}

impl Theme {
    /// Backwards-compatible alias; the built-in theme is now Kitty's default
    /// color scheme.
    pub fn one_half_dark() -> Self {
        Self::kitty_default()
    }

    pub fn kitty_default() -> Self {
        let mut palette = [0u32; 256];
        palette[..16].copy_from_slice(&KITTY_PALETTE);
        let levels = [0u8, 95, 135, 175, 215, 255];
        for r in 0..6 {
            for g in 0..6 {
                for b in 0..6 {
                    let idx = 16 + 36 * r + 6 * g + b;
                    palette[idx] =
                        ((levels[r] as u32) << 16) | ((levels[g] as u32) << 8) | levels[b] as u32;
                }
            }
        }
        for i in 0..24 {
            let v = 8 + 10 * i as u32;
            palette[232 + i] = (v << 16) | (v << 8) | v;
        }
        Self {
            background: 0x000000,
            foreground: 0xdddddd,
            cursor: 0xcccccc,
            cursor_text: 0x000000,
            selection_bg: 0xfffacd,
            selection_fg: 0x000000,
            match_bg: 0xcecb00,
            match_fg: 0x000000,
            current_match_bg: 0x1a8fff,
            current_match_fg: 0xffffff,
            overlay_surface: 0x1a1a1a,
            overlay_border: 0x3a3a3a,
            muted: 0x767676,
            accent: 0x1a8fff,
            palette,
        }
    }

    /// Built-in theme presets by name.
    pub fn preset(name: &str) -> Option<Self> {
        let key = name.trim().to_ascii_lowercase();
        let (bg, fg, accent, sel, pal): (u32, u32, u32, u32, [u32; 16]) = match key.as_str() {
            "kitty" | "" => return Some(Self::kitty_default()),
            "catppuccin-mocha" | "catppuccin" => (
                0x1e1e2e, 0xcdd6f4, 0x89b4fa, 0x585b70,
                [0x45475a, 0xf38ba8, 0xa6e3a1, 0xf9e2af, 0x89b4fa, 0xf5c2e7, 0x94e2d5, 0xbac2de,
                 0x585b70, 0xf38ba8, 0xa6e3a1, 0xf9e2af, 0x89b4fa, 0xf5c2e7, 0x94e2d5, 0xa6adc8],
            ),
            "dracula" => (
                0x282a36, 0xf8f8f2, 0xbd93f9, 0x44475a,
                [0x21222c, 0xff5555, 0x50fa7b, 0xf1fa8c, 0xbd93f9, 0xff79c6, 0x8be9fd, 0xf8f8f2,
                 0x6272a4, 0xff6e6e, 0x69ff94, 0xffffa5, 0xd6acff, 0xff92df, 0xa4ffff, 0xffffff],
            ),
            "gruvbox-dark" | "gruvbox" => (
                0x282828, 0xebdbb2, 0x83a598, 0x504945,
                [0x282828, 0xcc241d, 0x98971a, 0xd79921, 0x458588, 0xb16286, 0x689d6a, 0xa89984,
                 0x928374, 0xfb4934, 0xb8bb26, 0xfabd2f, 0x83a598, 0xd3869b, 0x8ec07c, 0xebdbb2],
            ),
            "nord" => (
                0x2e3440, 0xd8dee9, 0x88c0d0, 0x434c5e,
                [0x3b4252, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead, 0x88c0d0, 0xe5e9f0,
                 0x4c566a, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead, 0x8fbcbb, 0xeceff4],
            ),
            "tokyo-night" | "tokyonight" => (
                0x1a1b26, 0xc0caf5, 0x7aa2f7, 0x33467c,
                [0x15161e, 0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7, 0xbb9af7, 0x7dcfff, 0xa9b1d6,
                 0x414868, 0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7, 0xbb9af7, 0x7dcfff, 0xc0caf5],
            ),
            "solarized-dark" | "solarized" => (
                0x002b36, 0x839496, 0x268bd2, 0x073642,
                [0x073642, 0xdc322f, 0x859900, 0xb58900, 0x268bd2, 0xd33682, 0x2aa198, 0xeee8d5,
                 0x002b36, 0xcb4b16, 0x586e75, 0x657b83, 0x839496, 0x6c71c4, 0x93a1a1, 0xfdf6e3],
            ),
            _ => return None,
        };
        let mut out = Self::kitty_default();
        out.background = bg;
        out.foreground = fg;
        out.cursor = fg;
        out.cursor_text = bg;
        out.selection_bg = sel;
        out.selection_fg = fg;
        out.match_bg = pal[3];
        out.match_fg = bg;
        out.current_match_bg = accent;
        out.current_match_fg = bg;
        out.overlay_surface = mix_rgb(bg, fg, 0.10);
        out.overlay_border = mix_rgb(bg, fg, 0.28);
        out.muted = mix_rgb(bg, fg, 0.52);
        out.accent = accent;
        out.palette[..16].copy_from_slice(&pal);
        Some(out)
    }

    pub fn from_config(cfg: &ColorsConfig) -> Result<Self> {
        let name = cfg.theme.as_deref().unwrap_or("kitty");
        let mut t = Self::preset(name)
            .ok_or_else(|| anyhow::anyhow!("unknown colors.theme {name:?} (use kitty, catppuccin-mocha, dracula, gruvbox-dark, nord, tokyo-night or solarized-dark)"))?;
        fn hex(opt: &Option<String>, default: u32, name: &str) -> Result<u32> {
            match opt {
                Some(s) => parse_hex(s).with_context(|| format!("colors.{name}")),
                None => Ok(default),
            }
        }
        t.background = hex(&cfg.background, t.background, "background")?;
        t.foreground = hex(&cfg.foreground, t.foreground, "foreground")?;
        t.cursor = hex(&cfg.cursor, t.cursor, "cursor")?;
        t.cursor_text = hex(&cfg.cursor_text, t.cursor_text, "cursor_text")?;
        t.selection_bg = hex(
            &cfg.selection_background,
            t.selection_bg,
            "selection_background",
        )?;
        t.selection_fg = hex(
            &cfg.selection_foreground,
            t.selection_fg,
            "selection_foreground",
        )?;
        t.match_bg = hex(&cfg.match_background, t.match_bg, "match_background")?;
        t.match_fg = hex(&cfg.match_foreground, t.match_fg, "match_foreground")?;
        t.current_match_bg = hex(
            &cfg.current_match_background,
            t.current_match_bg,
            "current_match_background",
        )?;
        t.current_match_fg = hex(
            &cfg.current_match_foreground,
            t.current_match_fg,
            "current_match_foreground",
        )?;
        t.overlay_surface = hex(&cfg.overlay_surface, t.overlay_surface, "overlay_surface")?;
        t.overlay_border = hex(&cfg.overlay_border, t.overlay_border, "overlay_border")?;
        t.muted = hex(&cfg.muted, t.muted, "muted")?;
        t.accent = hex(&cfg.accent, t.accent, "accent")?;
        if let Some(pal) = &cfg.palette {
            if pal.len() != 16 {
                bail!("colors.palette must contain exactly 16 colors");
            }
            for (i, s) in pal.iter().enumerate() {
                t.palette[i] = parse_hex(s).with_context(|| format!("colors.palette[{i}]"))?;
            }
        }
        Ok(t)
    }

    /// Resolve a packed foreground color. `bold` and `brighten` drive optional
    /// bold-brightening of ANSI colors 0-7. `default` is used for default cells
    /// (so DECSCNM / reverse video can swap defaults).
    #[inline]
    pub fn resolve_fg(&self, c: u32, bold: bool, brighten: bool) -> u32 {
        match c & 0xFF00_0000 {
            COLOR_RGB_TAG => c & 0x00FF_FFFF,
            COLOR_IDX_TAG => {
                let mut idx = (c & 0xFF) as usize;
                if brighten && bold && idx < 8 {
                    idx += 8;
                }
                self.palette[idx]
            }
            COLOR_DEFAULT_BG => self.background,
            _ => self.foreground,
        }
    }

    #[inline]
    pub fn resolve_bg(&self, c: u32) -> u32 {
        match c & 0xFF00_0000 {
            COLOR_RGB_TAG => c & 0x00FF_FFFF,
            COLOR_IDX_TAG => self.palette[(c & 0xFF) as usize],
            COLOR_DEFAULT_FG => self.foreground,
            _ => self.background,
        }
    }
}

/// Parse `#rgb`, `#rrggbb` or `#rrggbbaa` (alpha ignored) into 0xRRGGBB.
pub fn parse_hex(s: &str) -> Result<u32> {
    let s = s.trim();
    let h = s.strip_prefix('#').unwrap_or(s);
    let digits: Vec<u8> = h
        .bytes()
        .map(|b| match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(|| anyhow!("invalid hex color: {s:?}"))?;
    match digits.len() {
        3 => Ok(((digits[0] as u32 * 17) << 16)
            | ((digits[1] as u32 * 17) << 8)
            | digits[2] as u32 * 17),
        6 | 8 => Ok(((digits[0] as u32) << 20 | (digits[1] as u32) << 16)
            | ((digits[2] as u32) << 12 | (digits[3] as u32) << 8)
            | ((digits[4] as u32) << 4 | digits[5] as u32)),
        _ => bail!("invalid hex color (need #rgb or #rrggbb): {s:?}"),
    }
}

/// Parse an X11 / OSC color specification (`#rrggbb`, `rgb:rr/gg/bb`, ...).
pub fn parse_osc_color(s: &str) -> Option<u32> {
    let s = s.trim();
    if s.starts_with('#') {
        return parse_hex(s).ok();
    }
    let lower = s.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("rgb:")
        .or_else(|| lower.strip_prefix("rgba:"))?;
    let mut parts = rest.split('/');
    let r = parse_x11_component(parts.next()?)?;
    let g = parse_x11_component(parts.next()?)?;
    let b = parse_x11_component(parts.next()?)?;
    Some((r << 16) | (g << 8) | b)
}

fn parse_x11_component(s: &str) -> Option<u32> {
    let s = s.trim();
    if s.is_empty() || s.len() > 4 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    let max = (1u32 << (4 * s.len())) - 1;
    Some((v * 255 + max / 2) / max)
}

#[inline]
pub fn srgb_channel_to_linear(c: u8) -> f32 {
    let f = c as f32 / 255.0;
    if f <= 0.04045 {
        f / 12.92
    } else {
        ((f + 0.055) / 1.055).powf(2.4)
    }
}

/// Convert 0xRRGGBB to linear RGB.
#[inline]
pub fn linear_rgb(rgb: u32) -> [f32; 3] {
    [
        srgb_channel_to_linear(((rgb >> 16) & 0xFF) as u8),
        srgb_channel_to_linear(((rgb >> 8) & 0xFF) as u8),
        srgb_channel_to_linear((rgb & 0xFF) as u8),
    ]
}

/// Format 0xRRGGBB as `rgb:rrrr/gggg/bbbb` for OSC color replies.
pub fn format_osc_rgb(rgb: u32) -> String {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    format!("rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}")
}

/// Mix two sRGB colors in linear light.
pub fn mix_linear(a: u32, b: u32, t: f32) -> u32 {
    let (la, lb) = (linear_rgb(a), linear_rgb(b));
    let mut out = 0u32;
    for (i, shift) in [(0usize, 16u32), (1, 8), (2, 0)] {
        let v = la[i] * (1.0 - t) + lb[i] * t;
        let s = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        out |= ((s.clamp(0.0, 1.0) * 255.0).round() as u32) << shift;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing() {
        assert_eq!(parse_hex("#282c34").unwrap(), 0x282c34);
        assert_eq!(parse_hex("#fff").unwrap(), 0xffffff);
        assert!(parse_hex("#12345").is_err());
    }

    #[test]
    fn osc_color_parsing() {
        assert_eq!(parse_osc_color("rgb:dcdc/dfdf/e4e4"), Some(0xdcdfe4));
        assert_eq!(parse_osc_color("rgb:ff/00/80"), Some(0xff0080));
        assert_eq!(parse_osc_color("#61afef"), Some(0x61afef));
    }

    #[test]
    fn theme_resolves_palette_and_brightening() {
        let t = Theme::kitty_default();
        // Kitty default palette.
        assert_eq!(t.resolve_fg(pack_indexed(1), false, true), 0xcc0403);
        let mut custom = t.clone();
        custom.palette[1] = 0x112233;
        assert_eq!(custom.resolve_fg(pack_indexed(1), false, true), 0x112233);
        assert_eq!(t.resolve_fg(COLOR_DEFAULT_FG, false, false), 0xdddddd);
        assert_eq!(t.resolve_bg(COLOR_DEFAULT_BG), 0x000000);
        assert_eq!(t.resolve_fg(pack_indexed(0), false, false), 0x000000);
        // Presets override the actual colors, e.g. Dracula's red.
        let dracula = Theme::preset("dracula").unwrap();
        assert_eq!(dracula.resolve_fg(pack_indexed(1), false, false), 0xff5555);
    }
}
