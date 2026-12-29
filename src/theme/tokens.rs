//! Design tokens.
//!
//! A theme only describes eight base colors (see [`Spec`]). Everything the UI
//! actually paints — borders, dividers, elevation, glow, shadows, semantic
//! colors — is derived once, here, so every one of the 56 themes behaves
//! identically instead of each palette hand-picking 22 values.
//!
//! The derivation is mirrored 1:1 by `tools/build_themes.py`, which is what
//! regenerates `palettes.rs` and the HTML preview in `docs/themes.html`.

use egui::Color32;

use super::ThemeFamily;

/// Straight RGBA, 8 bits per channel.
///
/// Colors are kept as plain tuples (never [`Color32`]) until the very end so all
/// color math happens on un-premultiplied values — `Color32` stores premultiplied
/// alpha, which would quietly corrupt every blend.
pub type Rgba = (u8, u8, u8, u8);

/// Fully opaque alpha.
pub const OPAQUE: u8 = 255;

/// `h(0x1e1e2e)` → opaque `#1e1e2e`. Keeps the palette table readable.
pub const fn h(hex: u32) -> Rgba {
    (
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
        OPAQUE,
    )
}

/// The eight base colors of a theme, plus its metadata.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    /// Human-facing name shown in the picker.
    pub label: &'static str,
    /// Picker grouping.
    pub family: ThemeFamily,
    /// Upstream project the palette was ported from (shown on hover).
    pub source: &'static str,
    /// Whether this is a dark theme. Drives egui's `Visuals` base and the
    /// alpha of every derived translucent token.
    pub dark: bool,
    /// Panel / window background.
    pub bg: Rgba,
    /// Raised surface (header chips, secondary buttons, cards).
    pub surface: Rgba,
    /// Key cap background.
    pub key: Rgba,
    /// Key cap background while hovered.
    pub hover: Rgba,
    /// Brand accent: active keys, focus rings, highlights.
    pub accent: Rgba,
    /// Primary text.
    pub text: Rgba,
    /// Secondary text and hints.
    pub muted: Rgba,
    /// Corner radius of a key cap, in points.
    pub rounding: f32,
}

/// The complete set of colors the UI draws with.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub is_dark: bool,

    // --- surfaces ---------------------------------------------------------
    pub panel_bg: Color32,
    pub surface_bg: Color32,
    /// One step above `surface_bg` (cards, hovered rows).
    pub elevation: Color32,
    pub key_bg: Color32,
    pub key_hover: Color32,
    pub key_active: Color32,
    pub action_key_bg: Color32,

    // --- text -------------------------------------------------------------
    pub key_text: Color32,
    pub muted_text: Color32,

    // --- accent & state ---------------------------------------------------
    pub accent: Color32,
    pub accent_soft: Color32,
    /// Translucent accent used by the key-ripple animation.
    pub bubble_color: Color32,
    /// Accent halo behind active keys / the microphone.
    pub glow: Color32,
    /// Outer ring for focused inputs.
    pub focus_ring: Color32,
    pub success: Color32,
    pub danger: Color32,

    // --- lines & depth ----------------------------------------------------
    pub border: Color32,
    pub divider: Color32,
    pub shadow: Color32,
    /// Tint used for the header bar gradient.
    pub top_bar_tint: Color32,

    // --- geometry ---------------------------------------------------------
    pub key_rounding: f32,
}

impl Palette {
    /// Expand a [`Spec`] into the full token set.
    ///
    /// Keep in sync with `derive()` in `tools/build_themes.py`.
    pub(crate) fn from_spec(spec: &Spec) -> Self {
        let dark = spec.dark;
        let accent_alpha = if dark { 48 } else { 42 };
        let bubble_alpha = if dark { 110 } else { 95 };
        let border_alpha = if dark { 34 } else { 40 };
        let shadow_alpha = if dark { 110 } else { 38 };

        Self {
            is_dark: dark,
            panel_bg: color(spec.bg),
            surface_bg: color(spec.surface),
            elevation: color(if dark {
                mix(spec.key, spec.text, 0.06)
            } else {
                mix(spec.key, h(0xffffff), 0.50)
            }),
            key_bg: color(spec.key),
            key_hover: color(spec.hover),
            key_active: color(spec.accent),
            action_key_bg: color(spec.surface),
            key_text: color(spec.text),
            muted_text: color(spec.muted),
            accent: color(spec.accent),
            accent_soft: color(tint(spec.accent, accent_alpha)),
            bubble_color: color(tint(spec.accent, bubble_alpha)),
            glow: color(tint(spec.accent, 60)),
            focus_ring: color(tint(spec.accent, 150)),
            success: color(if dark { h(0x3fb950) } else { h(0x1a7f37) }),
            danger: color(if dark { h(0xf85149) } else { h(0xcf222e) }),
            border: color(tint(spec.text, border_alpha)),
            divider: color(tint(mix(spec.bg, spec.text, 0.22), OPAQUE)),
            shadow: color((0, 0, 0, shadow_alpha)),
            top_bar_tint: color(tint(mix(spec.bg, spec.accent, 0.12), spec.bg.3)),
            key_rounding: spec.rounding,
        }
    }
}

/// Convert an un-premultiplied tuple into an egui color.
fn color(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0, c.1, c.2, c.3)
}

/// Replace the alpha channel.
fn tint(c: Rgba, alpha: u8) -> Rgba {
    (c.0, c.1, c.2, alpha)
}

/// Linear blend between two colors (`t = 0` → `a`, `t = 1` → `b`).
/// The result keeps `a`'s alpha.
fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let blend = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    (blend(a.0, b.0), blend(a.1, b.1), blend(a.2, b.2), a.3)
}

/// Alpha-composite a translucent color over an opaque one.
#[allow(dead_code)] // used by the contrast gates in `theme::tests`
pub fn composite(fg: Rgba, bg: Rgba) -> Rgba {
    if fg.3 == OPAQUE {
        return fg;
    }
    let a = fg.3 as f32 / 255.0;
    let blend = |f: u8, b: u8| -> u8 { (f as f32 * a + b as f32 * (1.0 - a)).round() as u8 };
    (
        blend(fg.0, bg.0),
        blend(fg.1, bg.1),
        blend(fg.2, bg.2),
        OPAQUE,
    )
}

/// WCAG 2.1 relative luminance.
#[allow(dead_code)] // used by the contrast gates in `theme::tests`
pub fn relative_luminance(c: Rgba) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.0) + 0.7152 * channel(c.1) + 0.0722 * channel(c.2)
}

/// WCAG 2.1 contrast ratio, from 1.0 (identical) to 21.0 (black on white).
#[allow(dead_code)] // used by the contrast gates in `theme::tests`
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = (la.max(lb), la.min(lb));
    (hi + 0.05) / (lo + 0.05)
}
