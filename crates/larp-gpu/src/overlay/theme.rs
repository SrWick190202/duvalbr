//! Theme palette and design tokens for the in-game overlays.
//!
//! Mirrors the launcher's CSS design tokens (`launcher/src/theme.css`,
//! `launcher/src/ui.css`), defaulting to the **DUVALBR** theme (the
//! beach at night: black glass and the amber of the street lamps) while preserving 100% compatibility with every
//! `LARP_OVERLAY_THEME` preset (`duvalbr`, `sunset`, `morning`, `ember`, `obsidian`, `paper`,
//! `zinc`, `chalk`, `ink`) and custom `key=#rrggbb` token overrides.

use std::sync::OnceLock;

/// Shared geometry tokens (logical px, multiplied by each overlay's scale)
/// used by both the F9 performance panel and the F10 settings menu so the two
/// read as one family. Radii mirror the launcher's `--dv-radius` (14px) and
/// `--dv-radius-sm` (8px).
pub(crate) mod metrics {
    /// Large bento card radius (hero card, settings / inspector cards).
    pub(crate) const RADIUS_CARD: f32 = 12.0;
    /// Small tile / row / nested well radius.
    pub(crate) const RADIUS_TILE: f32 = 8.0;
    /// Tight inner radius (graph well, value pills, keycaps).
    pub(crate) const RADIUS_INNER: f32 = 6.0;
    /// Height of the slim single-colour usage meters (GPU, VRAM).
    pub(crate) const METER_H: f32 = 5.0;
}

/// Base 13-token palette shared by every in-game overlay (F9 performance HUD,
/// F10 DUVALBR settings menu, pipeline progress bar, and advisor alerts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OverlayPalette {
    pub(crate) name: &'static str,
    pub(crate) bg: [u8; 3],
    pub(crate) bg_elevated: [u8; 3],
    pub(crate) surface: [u8; 3],
    pub(crate) surface_hover: [u8; 3],
    pub(crate) border: [u8; 3],
    pub(crate) border_strong: [u8; 3],
    pub(crate) fg: [u8; 3],
    pub(crate) fg_muted: [u8; 3],
    pub(crate) fg_subtle: [u8; 3],
    pub(crate) accent: [u8; 3],
    pub(crate) ok: [u8; 3],
    pub(crate) warn: [u8; 3],
    pub(crate) danger: [u8; 3],
}

/// The themes of the launcher that have a picture of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scene {
    Night,
    Sunset,
    Morning,
}

/// Linear RGB interpolation between `a` and `b` at factor `t` in `[0, 1]`.
pub(crate) fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    })
}

/// Pairs an RGB colour with an explicit opacity byte (`0..=255`).
#[inline]
pub(crate) const fn rgba([r, g, b]: [u8; 3], a: u8) -> [u8; 4] {
    [r, g, b, a]
}

fn parse_hex_rgb(value: &str) -> Option<[u8; 3]> {
    let hex = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

/// Perceived Rec.709 luminance (`0.0..=255.0`).
pub(crate) fn luma([r, g, b]: [u8; 3]) -> f32 {
    0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)
}

impl OverlayPalette {
    /// The launcher's default theme ("duvalbr"): the beach at night, soft black and the amber of the street lamps.
    pub(crate) const DUVALBR: Self = Self {
        name: "DUVALBR",
        bg: [0x0b, 0x0b, 0x0d],
        bg_elevated: [0x12, 0x12, 0x14],
        surface: [0x1b, 0x1a, 0x1d],
        surface_hover: [0x27, 0x25, 0x29],
        border: [0x30, 0x2e, 0x33],
        border_strong: [0x5d, 0x59, 0x60],
        fg: [0xf8, 0xf5, 0xf0],
        fg_muted: [0xc0, 0xbb, 0xb8],
        fg_subtle: [0x8c, 0x87, 0x85],
        accent: [0xff, 0xc2, 0x55],
        ok: [0x5f, 0xe0, 0xb4],
        warn: [0xff, 0x9f, 0x5a],
        danger: [0xff, 0x6b, 0x72],
    };

    /// The beach in the morning ("morning"): white, turquoise, and the coral of the parasols.
    pub(crate) const MORNING: Self = Self {
        name: "MORNING",
        bg: [0xed, 0xf5, 0xf5],
        bg_elevated: [0xff, 0xff, 0xff],
        surface: [0xe0, 0xed, 0xee],
        surface_hover: [0xcf, 0xe2, 0xe4],
        border: [0xc2, 0xd8, 0xda],
        border_strong: [0x82, 0xaa, 0xb0],
        fg: [0x0e, 0x2a, 0x32],
        fg_muted: [0x3f, 0x5f, 0x67],
        fg_subtle: [0x67, 0x85, 0x8b],
        accent: [0xcf, 0x2f, 0x4b],
        ok: [0x1b, 0x75, 0x58],
        warn: [0x8f, 0x5d, 0x0b],
        danger: [0xb3, 0x26, 0x1e],
    };

    /// The beach at sunset ("sunset"): a violet night with the pink and orange of the sky.
    pub(crate) const SUNSET: Self = Self {
        name: "SUNSET",
        bg: [0x0e, 0x08, 0x19],
        bg_elevated: [0x15, 0x0c, 0x26],
        surface: [0x1f, 0x12, 0x36],
        surface_hover: [0x2b, 0x1a, 0x49],
        border: [0x3a, 0x24, 0x60],
        border_strong: [0x6a, 0x47, 0x96],
        fg: [0xff, 0xf5, 0xf0],
        fg_muted: [0xcd, 0xb9, 0xd8],
        fg_subtle: [0x9a, 0x85, 0xad],
        accent: [0xff, 0x7a, 0x9e],
        ok: [0x5f, 0xe0, 0xc4],
        warn: [0xff, 0xc6, 0x5c],
        danger: [0xff, 0x6b, 0x5e],
    };

    pub(crate) const EMBER: Self = Self {
        name: "EMBER",
        bg: [0x0c, 0x0b, 0x0a],
        bg_elevated: [0x14, 0x12, 0x10],
        surface: [0x1c, 0x19, 0x17],
        surface_hover: [0x26, 0x22, 0x1f],
        border: [0x2a, 0x25, 0x22],
        border_strong: [0x43, 0x3b, 0x35],
        fg: [0xf5, 0xf2, 0xee],
        fg_muted: [0xa8, 0x9f, 0x96],
        fg_subtle: [0x73, 0x6a, 0x62],
        accent: [0xf9, 0x73, 0x16],
        ok: [0x4a, 0xde, 0x80],
        warn: [0xfb, 0xbf, 0x24],
        danger: [0xf8, 0x71, 0x71],
    };

    pub(crate) const OBSIDIAN: Self = Self {
        name: "OBSIDIAN",
        bg: [0x0c, 0x0c, 0x0c],
        bg_elevated: [0x12, 0x12, 0x12],
        surface: [0x18, 0x18, 0x18],
        surface_hover: [0x22, 0x22, 0x22],
        border: [0x26, 0x26, 0x26],
        border_strong: [0x3e, 0x3e, 0x3e],
        fg: [0xf2, 0xf2, 0xf2],
        fg_muted: [0xa3, 0xa3, 0xa3],
        fg_subtle: [0x6e, 0x6e, 0x6e],
        accent: [0xf5, 0xf5, 0xf5],
        ok: [0x7f, 0xa6, 0x8a],
        warn: [0xbf, 0xa0, 0x6c],
        danger: [0xbf, 0x75, 0x75],
    };

    pub(crate) const PAPER: Self = Self {
        name: "PAPER",
        bg: [0xf7, 0xf6, 0xf3],
        bg_elevated: [0xfd, 0xfd, 0xfc],
        surface: [0xef, 0xed, 0xe8],
        surface_hover: [0xe5, 0xe2, 0xdb],
        border: [0xde, 0xdb, 0xd4],
        border_strong: [0xb5, 0xb0, 0xa6],
        fg: [0x14, 0x14, 0x13],
        fg_muted: [0x52, 0x50, 0x4c],
        fg_subtle: [0x82, 0x7f, 0x78],
        accent: [0x14, 0x14, 0x13],
        ok: [0x3f, 0x6b, 0x4b],
        warn: [0x8f, 0x6c, 0x2e],
        danger: [0x94, 0x3d, 0x3d],
    };

    pub(crate) const ZINC: Self = Self {
        name: "ZINC",
        bg: [0x18, 0x18, 0x1b],
        bg_elevated: [0x1f, 0x1f, 0x23],
        surface: [0x27, 0x27, 0x2c],
        surface_hover: [0x31, 0x31, 0x38],
        border: [0x32, 0x32, 0x3a],
        border_strong: [0x4d, 0x4d, 0x59],
        fg: [0xf4, 0xf4, 0xf6],
        fg_muted: [0xa1, 0xa1, 0xaa],
        fg_subtle: [0x71, 0x71, 0x7a],
        accent: [0xf4, 0xf4, 0xf6],
        ok: [0x7e, 0xa6, 0x8d],
        warn: [0xc2, 0xa4, 0x6e],
        danger: [0xc2, 0x78, 0x7c],
    };

    pub(crate) const CHALK: Self = Self {
        name: "CHALK",
        bg: [0xe6, 0xe6, 0xe4],
        bg_elevated: [0xf0, 0xf0, 0xee],
        surface: [0xdc, 0xdc, 0xd9],
        surface_hover: [0xd0, 0xd0, 0xcc],
        border: [0xc4, 0xc4, 0xc0],
        border_strong: [0x92, 0x92, 0x8d],
        fg: [0x17, 0x17, 0x17],
        fg_muted: [0x4a, 0x4a, 0x48],
        fg_subtle: [0x72, 0x72, 0x6f],
        accent: [0x1a, 0x1a, 0x1a],
        ok: [0x38, 0x61, 0x44],
        warn: [0x87, 0x64, 0x28],
        danger: [0x8c, 0x38, 0x38],
    };

    pub(crate) const INK: Self = Self {
        name: "INK",
        bg: [0x00, 0x00, 0x00],
        bg_elevated: [0x08, 0x08, 0x08],
        surface: [0x11, 0x11, 0x11],
        surface_hover: [0x1d, 0x1d, 0x1d],
        border: [0x2c, 0x2c, 0x2c],
        border_strong: [0x68, 0x68, 0x68],
        fg: [0xff, 0xff, 0xff],
        fg_muted: [0xc2, 0xc2, 0xc2],
        fg_subtle: [0x80, 0x80, 0x80],
        accent: [0xff, 0xff, 0xff],
        ok: [0xff, 0xff, 0xff],
        warn: [0xb8, 0xb8, 0xb8],
        danger: [0xff, 0xff, 0xff],
    };

    pub(crate) fn from_preset(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "duvalbr" => Some(Self::DUVALBR),
            "sunset" => Some(Self::SUNSET),
            "morning" => Some(Self::MORNING),
            "ember" => Some(Self::EMBER),
            "obsidian" => Some(Self::OBSIDIAN),
            "paper" => Some(Self::PAPER),
            "zinc" => Some(Self::ZINC),
            "chalk" => Some(Self::CHALK),
            "ink" => Some(Self::INK),
            _ => None,
        }
    }

    pub(crate) fn parse(spec: &str) -> Self {
        let mut p = Self::DUVALBR;
        for part in spec.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            if let Some((key, val)) = part.split_once('=') {
                if key.eq_ignore_ascii_case("preset") {
                    if let Some(preset) = Self::from_preset(val) {
                        p = preset;
                    }
                    continue;
                }
                let Some(rgb) = parse_hex_rgb(val) else { continue };
                match key.trim().to_ascii_lowercase().as_str() {
                    "bg" => p.bg = rgb,
                    "bg-elevated" => p.bg_elevated = rgb,
                    "surface" => p.surface = rgb,
                    "surface-hover" => p.surface_hover = rgb,
                    "border" => p.border = rgb,
                    "border-strong" => p.border_strong = rgb,
                    "fg" => p.fg = rgb,
                    "fg-muted" => p.fg_muted = rgb,
                    "fg-subtle" => p.fg_subtle = rgb,
                    "accent" => p.accent = rgb,
                    "ok" => p.ok = rgb,
                    "warn" => p.warn = rgb,
                    "danger" => p.danger = rgb,
                    _ => {}
                }
            } else if let Some(preset) = Self::from_preset(part) {
                p = preset;
            }
        }
        p
    }

    pub(crate) fn selected_band(&self) -> [u8; 3] {
        blend(self.surface, self.accent, 0.20)
    }

    pub(crate) fn text(&self) -> [u8; 3] {
        blend(self.fg, self.fg_muted, 0.12)
    }

    /// Which of the beaches this palette belongs to, if its colours are still the beach's own.
    pub(crate) fn scene(&self) -> Option<Scene> {
        [(Self::DUVALBR, Scene::Night), (Self::SUNSET, Scene::Sunset), (Self::MORNING, Scene::Morning)]
            .into_iter()
            .find(|(own, _)| self.name == own.name && self.bg == own.bg && self.accent == own.accent)
            .map(|(_, scene)| scene)
    }

    pub(crate) fn is_light(&self) -> bool {
        luma(self.bg) > 128.0
    }
}

/// Full Glassmorphism UI palette derived from an [`OverlayPalette`].
#[derive(Debug, Clone, Copy)]
// Every preset fills the full token set; the minimal panels use a subset.
#[allow(dead_code)]
pub(crate) struct GlassTheme {
    pub(crate) palette: OverlayPalette,
    pub(crate) is_light: bool,

    // Outer floating shell glass backdrop
    pub(crate) shell_top: [u8; 4],
    pub(crate) shell_bottom: [u8; 4],
    pub(crate) header_top: [u8; 4],
    pub(crate) header_bottom: [u8; 4],
    pub(crate) footer_bg: [u8; 4],

    // Bento cards & nested surfaces
    pub(crate) card_top: [u8; 4],
    pub(crate) card_bottom: [u8; 4],
    pub(crate) card_nested: [u8; 4],
    pub(crate) pill_rail_bg: [u8; 4],
    pub(crate) pill_bg: [u8; 4],

    // Borders & top specular glass highlights
    pub(crate) border_outer: [u8; 4],
    pub(crate) border_card: [u8; 4],
    pub(crate) border_focus: [u8; 4],
    pub(crate) top_sheen: [u8; 4],
    pub(crate) divider: [u8; 4],

    // Signature gradients & DUVALBR accents
    pub(crate) accent_primary: [u8; 3],
    pub(crate) accent_warm: [u8; 3],
    pub(crate) accent_cool: [u8; 3],
    pub(crate) active_tab_start: [u8; 3],
    pub(crate) active_tab_end: [u8; 3],
    pub(crate) active_tab_fg: [u8; 3],
    pub(crate) horizon_stops: [(f32, [u8; 4]); 5],

    // Ambient glass corner glows (radial)
    pub(crate) glow_tl: [u8; 4],
    pub(crate) glow_tr: [u8; 4],
    pub(crate) glow_br: [u8; 4],

    // Interactive row states
    pub(crate) row_alt: [u8; 4],
    pub(crate) row_hover: [u8; 4],
    pub(crate) row_sel_left: [u8; 4],
    pub(crate) row_sel_right: [u8; 4],
    pub(crate) row_sel_border: [u8; 4],

    // Widgets: toggles, sliders, segmented edit pill, keycaps
    pub(crate) toggle_on_start: [u8; 3],
    pub(crate) toggle_on_end: [u8; 3],
    pub(crate) toggle_off_bg: [u8; 4],
    pub(crate) toggle_thumb: [u8; 3],
    pub(crate) slider_track: [u8; 4],
    pub(crate) slider_fill_start: [u8; 3],
    pub(crate) slider_fill_end: [u8; 3],
    pub(crate) keycap_bg: [u8; 4],
    pub(crate) keycap_border: [u8; 4],
    pub(crate) shadow_rgb: [u8; 3],
    pub(crate) shadow_alpha: f32,

    // Live readouts: one calm blue for FPS, frame time and usage meters
    // (never recoloured by value).
    pub(crate) metric: [u8; 3],
    pub(crate) meter_track: [u8; 4],
    /// Optional Vice backdrop for the shell (165deg stops, alpha scaled
    /// by the shell opacity); `None` keeps the plain vertical glass.
    pub(crate) shell_night: Option<[(f32, [u8; 4]); 3]>,
    /// Optional neon gradient for the frame-time line.
    pub(crate) graph_stops: Option<[(f32, [u8; 4]); 3]>,
}

impl GlassTheme {
    pub(crate) fn from_palette(p: OverlayPalette) -> Self {
        let is_light = p.is_light();

        if p.scene() == Some(Scene::Night) {
            // Black glass, the amber of the lamps for what is chosen, neon pink and teal beside it.
            let amber = [0xff, 0xc2, 0x55];
            let coral = [0xff, 0x9a, 0x5c];
            let neon = [0xff, 0x5c, 0x94];
            let teal = [0x7a, 0xdc, 0xe0];
            return Self {
                palette: p,
                is_light: false,
                shell_top: [0x12, 0x12, 0x15, 218],
                shell_bottom: [0x08, 0x08, 0x0a, 226],
                header_top: [0x0a, 0x0a, 0x0c, 120],
                header_bottom: [0x1c, 0x1b, 0x1f, 96],
                footer_bg: [0x08, 0x08, 0x0a, 110],
                card_top: [0x25, 0x23, 0x28, 150],
                card_bottom: [0x16, 0x15, 0x18, 170],
                card_nested: [0x2d, 0x2b, 0x30, 170],
                pill_rail_bg: [0x0c, 0x0c, 0x0e, 200],
                pill_bg: [0x27, 0x25, 0x29, 190],
                border_outer: [0xf4, 0xec, 0xe2, 50],
                border_card: [0xf4, 0xec, 0xe2, 36],
                border_focus: [0xff, 0xd0, 0x80, 148],
                top_sheen: [0xff, 0xf6, 0xea, 52],
                divider: [0xec, 0xe2, 0xda, 32],
                accent_primary: amber,
                accent_warm: p.warn,
                accent_cool: teal,
                active_tab_start: amber,
                active_tab_end: coral,
                active_tab_fg: [0x22, 0x14, 0x02],
                horizon_stops: [
                    (0.00, [0x3a, 0x37, 0x3d, 220]),
                    (0.24, [0xff, 0x5c, 0x94, 245]),
                    (0.50, [0xff, 0xe7, 0xb0, 255]),
                    (0.76, [0xff, 0xc2, 0x55, 255]),
                    (1.00, [0xff, 0x9a, 0x5c, 235]),
                ],
                glow_tl: [0xff, 0x5c, 0x94, 22],
                glow_tr: [0xff, 0xc2, 0x55, 20],
                glow_br: [0xff, 0xc2, 0x55, 16],
                row_alt: [0x27, 0x25, 0x29, 48],
                row_hover: [0xff, 0xc2, 0x55, 30],
                row_sel_left: [0xff, 0xc2, 0x55, 46],
                row_sel_right: [0xff, 0x5c, 0x94, 26],
                row_sel_border: [0xff, 0xd2, 0x86, 114],
                toggle_on_start: neon,
                toggle_on_end: amber,
                toggle_off_bg: [0x2a, 0x28, 0x2d, 220],
                toggle_thumb: [0xff, 0xff, 0xff],
                slider_track: [0x2e, 0x2c, 0x31, 230],
                slider_fill_start: neon,
                slider_fill_end: amber,
                keycap_bg: [0x27, 0x25, 0x29, 215],
                keycap_border: [0xf4, 0xec, 0xe2, 60],
                shadow_rgb: [0x00, 0x00, 0x00],
                shadow_alpha: 0.62,
                metric: teal,
                meter_track: [0x2e, 0x2c, 0x31, 200],
                // The sky from its top to the horizon.
                shell_night: Some([
                    (0.00, [0x16, 0x16, 0x19, 255]),
                    (0.55, [0x0b, 0x0b, 0x0d, 255]),
                    (1.00, [0x26, 0x20, 0x20, 255]),
                ]),
                graph_stops: Some([
                    (0.00, [0x5f, 0xe0, 0xc4, 255]),
                    (0.55, [0xff, 0xc2, 0x55, 255]),
                    (1.00, [0xff, 0x7a, 0x72, 255]),
                ]),
            };
        }

        if p.scene() == Some(Scene::Sunset) {
            // Violet night glass, pink for what is chosen, orange and teal beside it.
            let pink = [0xff, 0x7a, 0x9e];
            let orange = [0xff, 0xb0, 0x66];
            let violet = [0xa9, 0x5c, 0xf0];
            let teal = [0x7a, 0xdc, 0xe0];
            return Self {
                palette: p,
                is_light: false,
                shell_top: [0x10, 0x09, 0x1f, 218],
                shell_bottom: [0x0b, 0x05, 0x16, 226],
                header_top: [0x0d, 0x07, 0x1a, 120],
                header_bottom: [0x1b, 0x0f, 0x33, 96],
                footer_bg: [0x0b, 0x05, 0x16, 110],
                card_top: [0x2a, 0x17, 0x47, 150],
                card_bottom: [0x1b, 0x0e, 0x30, 170],
                card_nested: [0x34, 0x1d, 0x55, 170],
                pill_rail_bg: [0x10, 0x08, 0x20, 200],
                pill_bg: [0x2b, 0x1a, 0x49, 190],
                border_outer: [0xff, 0xdc, 0xee, 50],
                border_card: [0xff, 0xdc, 0xee, 36],
                border_focus: [0xff, 0xa0, 0xbc, 148],
                top_sheen: [0xff, 0xea, 0xe4, 52],
                divider: [0xf4, 0xcc, 0xe8, 32],
                accent_primary: pink,
                accent_warm: p.warn,
                accent_cool: teal,
                active_tab_start: pink,
                active_tab_end: orange,
                active_tab_fg: [0x1c, 0x07, 0x18],
                horizon_stops: [
                    (0.00, [0x7a, 0x3c, 0xe0, 220]),
                    (0.24, [0xd8, 0x5c, 0xd0, 245]),
                    (0.50, [0xff, 0xf5, 0xf0, 255]),
                    (0.76, [0xff, 0x7a, 0x9e, 255]),
                    (1.00, [0xff, 0xb0, 0x66, 235]),
                ],
                glow_tl: [0xff, 0x7a, 0x9e, 32],
                glow_tr: [0xff, 0xb0, 0x66, 24],
                glow_br: [0x8a, 0x3c, 0xe0, 32],
                row_alt: [0x2b, 0x1a, 0x49, 48],
                row_hover: [0xff, 0xb0, 0x66, 34],
                row_sel_left: [0xff, 0x7a, 0x9e, 52],
                row_sel_right: [0x8a, 0x3c, 0xe0, 38],
                row_sel_border: [0xff, 0xa8, 0xc2, 114],
                toggle_on_start: violet,
                toggle_on_end: pink,
                toggle_off_bg: [0x30, 0x1c, 0x50, 220],
                toggle_thumb: [0xff, 0xff, 0xff],
                slider_track: [0x33, 0x1e, 0x55, 230],
                slider_fill_start: violet,
                slider_fill_end: pink,
                keycap_bg: [0x2b, 0x1a, 0x49, 215],
                keycap_border: [0xff, 0xdc, 0xee, 60],
                shadow_rgb: [0x06, 0x02, 0x0c],
                shadow_alpha: 0.62,
                metric: teal,
                meter_track: [0x33, 0x1e, 0x55, 200],
                // The sky from its top to the horizon.
                shell_night: Some([
                    (0.00, [0x12, 0x0a, 0x26, 255]),
                    (0.55, [0x0e, 0x08, 0x19, 255]),
                    (1.00, [0x3a, 0x14, 0x40, 255]),
                ]),
                graph_stops: Some([
                    (0.00, [0x5f, 0xe0, 0xc4, 255]),
                    (0.55, [0xff, 0x7a, 0x9e, 255]),
                    (1.00, [0xff, 0xc6, 0x5c, 255]),
                ]),
            };
        }

        if is_light {
            let accent_fg = [0xfd, 0xfd, 0xfc];
            let warm = p.warn;
            let cool = p.ok;
            return Self {
                palette: p,
                is_light: true,
                shell_top: rgba(p.bg_elevated, 232),
                shell_bottom: rgba(p.bg, 238),
                header_top: rgba(p.bg_elevated, 150),
                header_bottom: rgba(p.surface, 130),
                footer_bg: rgba(p.surface, 140),
                card_top: rgba(p.bg_elevated, 218),
                card_bottom: rgba(p.surface, 200),
                card_nested: rgba(p.surface, 225),
                pill_rail_bg: rgba(p.surface_hover, 225),
                pill_bg: rgba(p.bg_elevated, 230),
                border_outer: rgba(p.border_strong, 145),
                border_card: rgba(p.border_strong, 96),
                border_focus: rgba(p.accent, 175),
                top_sheen: [0xff, 0xff, 0xff, 160],
                divider: rgba(p.border_strong, 72),
                accent_primary: p.accent,
                accent_warm: warm,
                accent_cool: cool,
                active_tab_start: p.accent,
                active_tab_end: blend(p.accent, p.border_strong, 0.25),
                active_tab_fg: accent_fg,
                horizon_stops: [
                    (0.00, rgba(p.border_strong, 160)),
                    (0.25, rgba(p.fg_muted, 200)),
                    (0.50, rgba(p.accent, 235)),
                    (0.75, rgba(p.fg_muted, 200)),
                    (1.00, rgba(p.border_strong, 160)),
                ],
                glow_tl: rgba(p.accent, 12),
                glow_tr: rgba(p.warn, 12),
                glow_br: rgba(p.ok, 10),
                row_alt: rgba(p.surface, 90),
                row_hover: rgba(p.surface_hover, 170),
                row_sel_left: rgba(p.accent, 28),
                row_sel_right: rgba(p.accent, 14),
                row_sel_border: rgba(p.accent, 120),
                toggle_on_start: p.accent,
                toggle_on_end: blend(p.accent, p.ok, 0.35),
                toggle_off_bg: rgba(p.surface_hover, 235),
                toggle_thumb: [0xff, 0xff, 0xff],
                slider_track: rgba(p.border, 240),
                slider_fill_start: p.accent,
                slider_fill_end: blend(p.accent, p.ok, 0.30),
                keycap_bg: rgba(p.bg_elevated, 245),
                keycap_border: rgba(p.border_strong, 140),
                shadow_rgb: [0x14, 0x14, 0x14],
                shadow_alpha: 0.34,
                metric: [0x25, 0x63, 0xeb],
                meter_track: rgba(p.border, 240),
                shell_night: None,
                graph_stops: None,
            };
        }

        // Dark custom / non-Sunset presets (Ember, Obsidian, Zinc, Ink, custom overrides).
        let active_fg = if luma(p.accent) > 155.0 { p.bg } else { [0xff, 0xff, 0xff] };
        let accent_end = blend(p.accent, p.warn, 0.35);
        Self {
            palette: p,
            is_light: false,
            shell_top: rgba(p.bg_elevated, 216),
            shell_bottom: rgba(p.bg, 224),
            header_top: rgba(p.bg, 120),
            header_bottom: rgba(p.bg_elevated, 96),
            footer_bg: rgba(p.bg, 110),
            card_top: rgba(p.bg_elevated, 198),
            card_bottom: rgba(p.bg, 214),
            card_nested: rgba(p.surface, 196),
            pill_rail_bg: rgba(p.bg, 214),
            pill_bg: rgba(p.surface, 198),
            border_outer: rgba(p.border_strong, 125),
            border_card: rgba(p.border_strong, 88),
            border_focus: rgba(p.accent, 155),
            top_sheen: rgba(p.fg, 36),
            divider: rgba(p.border_strong, 68),
            accent_primary: p.accent,
            accent_warm: p.warn,
            accent_cool: p.ok,
            active_tab_start: p.accent,
            active_tab_end: accent_end,
            active_tab_fg: active_fg,
            horizon_stops: [
                (0.00, rgba(p.border_strong, 190)),
                (0.28, rgba(p.accent, 235)),
                (0.50, rgba(p.fg, 240)),
                (0.76, rgba(p.accent, 235)),
                (1.00, rgba(p.warn, 210)),
            ],
            glow_tl: rgba(p.accent, 26),
            glow_tr: rgba(p.warn, 16),
            glow_br: rgba(p.border_strong, 24),
            row_alt: rgba(p.surface, 56),
            row_hover: rgba(p.surface_hover, 130),
            row_sel_left: rgba(p.accent, 48),
            row_sel_right: rgba(p.surface_hover, 110),
            row_sel_border: rgba(p.accent, 128),
            toggle_on_start: p.accent,
            toggle_on_end: accent_end,
            toggle_off_bg: rgba(p.surface, 230),
            toggle_thumb: if luma(p.accent) > 200.0 { p.bg } else { [0xff, 0xff, 0xff] },
            slider_track: rgba(p.surface_hover, 230),
            slider_fill_start: p.accent,
            slider_fill_end: accent_end,
            keycap_bg: rgba(p.surface, 224),
            keycap_border: rgba(p.border_strong, 120),
            shadow_rgb: [0x00, 0x00, 0x00],
            shadow_alpha: 0.60,
            metric: [0x60, 0xa5, 0xfa],
            meter_track: rgba(p.surface_hover, 210),
            shell_night: None,
            graph_stops: None,
        }
    }
}

pub(crate) fn palette() -> &'static OverlayPalette {
    static PALETTE: OnceLock<OverlayPalette> = OnceLock::new();
    PALETTE.get_or_init(|| {
        std::env::var("LARP_OVERLAY_THEME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|s| OverlayPalette::parse(&s))
            .unwrap_or(OverlayPalette::DUVALBR)
    })
}

pub(crate) fn glass_theme() -> &'static GlassTheme {
    static GLASS: OnceLock<GlassTheme> = OnceLock::new();
    GLASS.get_or_init(|| GlassTheme::from_palette(*palette()))
}
