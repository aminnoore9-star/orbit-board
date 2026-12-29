//! Theme system: 56 curated palettes in 16 families.
//!
//! * `palettes.rs` — generated palette table (see `tools/themes.json`)
//! * `tokens.rs` — derives the full design-token set from a palette
//!
//! Adding a theme is a data change: append an entry to `tools/themes.json`,
//! run `python3 tools/build_themes.py`, and both the Rust table and the HTML
//! preview in `docs/themes.html` are regenerated. The generator refuses to emit
//! palettes that fail the WCAG contrast gates, and `cargo test` re-checks them.

mod palettes;
pub mod tokens;

pub use tokens::Palette;

use egui::{Rounding, Shadow, Stroke, Vec2, Visuals};
use serde::{Deserialize, Serialize};

/// Every shipped theme.
///
/// Variant names are part of the on-disk config format — never rename an
/// existing variant, only append new ones.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize, Default)]
pub enum ThemeKind {
    // Orbit originals
    #[default]
    MatteOrbit,
    LiquidGlass,
    SnowdriftPolar,
    MaterialExpressive,
    AmoledBlack,
    CarmineRed,
    WarmOchre,
    CobaltSlate,
    ChalkWhite,
    EmeraldForest,
    // Pastel & Material You
    BlushLilac,
    CottonCandy,
    SunsetPeach,
    FreshMint,
    OceanTeal,
    SakuraLight,
    // Catppuccin
    CatppuccinMocha,
    CatppuccinMacchiato,
    CatppuccinFrappe,
    CatppuccinLatte,
    // Tokyo Night
    TokyoNight,
    TokyoNightStorm,
    TokyoNightDay,
    // Rosé Pine
    RosePineMain,
    RosePineMoon,
    RosePineDawn,
    // Kanagawa
    KanagawaWave,
    KanagawaDragon,
    KanagawaLotus,
    // Nord
    NordFrost,
    NordLight,
    // GitHub Primer
    GitHubDark,
    GitHubLight,
    // Dracula
    DraculaNight,
    DraculaAlucard,
    // Gruvbox
    GruvboxDark,
    GruvboxLight,
    // Everforest
    EverforestDark,
    EverforestLight,
    // Ayu
    AyuMirage,
    AyuLight,
    // One Dark
    OneDarkPro,
    OneLight,
    // Nightfox
    Nightfox,
    Nordfox,
    Dayfox,
    // Solarized
    SolarizedLight,
    SolarizedDark,
    // Modern SaaS
    MaterialPalenight,
    Synthwave84,
    Vesper,
    Poimandres,
    Horizon,
    GeistDark,
    LinearDark,
    RadixDark,
}

/// Picker grouping for [`ThemeKind`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ThemeFamily {
    Orbit,
    Pastel,
    Catppuccin,
    TokyoNight,
    RosePine,
    Kanagawa,
    Nord,
    GitHub,
    Dracula,
    Gruvbox,
    Everforest,
    Ayu,
    OneDark,
    Nightfox,
    Solarized,
    Modern,
}

impl ThemeFamily {
    /// Number of families.
    pub const COUNT: usize = palettes::FAMILIES.len();

    /// Families in picker order.
    pub const fn all() -> &'static [ThemeFamily] {
        palettes::FAMILIES
    }

    /// Section heading in the theme gallery.
    pub fn label(&self) -> &'static str {
        match self {
            ThemeFamily::Orbit => "🪐 Orbit Originals",
            ThemeFamily::Pastel => "🌸 Pastel & Material You",
            ThemeFamily::Catppuccin => "🐱 Catppuccin",
            ThemeFamily::TokyoNight => "🗼 Tokyo Night",
            ThemeFamily::RosePine => "🌹 Rosé Pine",
            ThemeFamily::Kanagawa => "🌊 Kanagawa",
            ThemeFamily::Nord => "❄ Nord",
            ThemeFamily::GitHub => "🐙 GitHub Primer",
            ThemeFamily::Dracula => "🧛 Dracula",
            ThemeFamily::Gruvbox => "🟫 Gruvbox",
            ThemeFamily::Everforest => "🌲 Everforest",
            ThemeFamily::Ayu => "🖋 Ayu",
            ThemeFamily::OneDark => "🕶 One Dark",
            ThemeFamily::Nightfox => "🦊 Nightfox",
            ThemeFamily::Solarized => "☀ Solarized",
            ThemeFamily::Modern => "⚡ Modern SaaS",
        }
    }

    /// One-line description for the gallery.
    pub fn tagline(&self) -> &'static str {
        match self {
            ThemeFamily::Orbit => "Hand-tuned palettes that ship with Orbit Board",
            ThemeFamily::Pastel => "Soft PixelBoard / Gboard Pro pastels",
            ThemeFamily::Catppuccin => "Soothing pastel palette — all four flavours",
            ThemeFamily::TokyoNight => "Neon-lit navy by folke",
            ThemeFamily::RosePine => "All natural pine, faux fur and soho vibes",
            ThemeFamily::Kanagawa => "Ink-wash palette inspired by Hokusai's prints",
            ThemeFamily::Nord => "Arctic, north-bluish color palette",
            ThemeFamily::GitHub => "GitHub's own Primer design tokens",
            ThemeFamily::Dracula => "The classic dark theme, plus light Alucard",
            ThemeFamily::Gruvbox => "Retro groove, warm and earthy",
            ThemeFamily::Everforest => "Comfortable green-tinted scheme",
            ThemeFamily::Ayu => "Simple, bright and elegant",
            ThemeFamily::OneDark => "Atom's iconic One Dark / One Light",
            ThemeFamily::Nightfox => "Fox family: Nightfox, Nordfox, Dayfox",
            ThemeFamily::Solarized => "Ethan Schoonover's precision palette",
            ThemeFamily::Modern => "Palenight, Synthwave, Vesper, Poimandres, Horizon, Geist, Linear, Radix",
        }
    }

    /// The themes that belong to this family, in picker order.
    pub fn themes(&self) -> impl Iterator<Item = ThemeKind> + 'static {
        let family = *self;
        ALL.iter().copied().filter(move |t| t.family() == family)
    }
}

/// Every theme, in picker order.
const ALL: &[ThemeKind] = &[
    ThemeKind::MatteOrbit,
    ThemeKind::LiquidGlass,
    ThemeKind::SnowdriftPolar,
    ThemeKind::MaterialExpressive,
    ThemeKind::AmoledBlack,
    ThemeKind::CarmineRed,
    ThemeKind::WarmOchre,
    ThemeKind::CobaltSlate,
    ThemeKind::ChalkWhite,
    ThemeKind::EmeraldForest,
    ThemeKind::BlushLilac,
    ThemeKind::CottonCandy,
    ThemeKind::SunsetPeach,
    ThemeKind::FreshMint,
    ThemeKind::OceanTeal,
    ThemeKind::SakuraLight,
    ThemeKind::CatppuccinMocha,
    ThemeKind::CatppuccinMacchiato,
    ThemeKind::CatppuccinFrappe,
    ThemeKind::CatppuccinLatte,
    ThemeKind::TokyoNight,
    ThemeKind::TokyoNightStorm,
    ThemeKind::TokyoNightDay,
    ThemeKind::RosePineMain,
    ThemeKind::RosePineMoon,
    ThemeKind::RosePineDawn,
    ThemeKind::KanagawaWave,
    ThemeKind::KanagawaDragon,
    ThemeKind::KanagawaLotus,
    ThemeKind::NordFrost,
    ThemeKind::NordLight,
    ThemeKind::GitHubDark,
    ThemeKind::GitHubLight,
    ThemeKind::DraculaNight,
    ThemeKind::DraculaAlucard,
    ThemeKind::GruvboxDark,
    ThemeKind::GruvboxLight,
    ThemeKind::EverforestDark,
    ThemeKind::EverforestLight,
    ThemeKind::AyuMirage,
    ThemeKind::AyuLight,
    ThemeKind::OneDarkPro,
    ThemeKind::OneLight,
    ThemeKind::Nightfox,
    ThemeKind::Nordfox,
    ThemeKind::Dayfox,
    ThemeKind::SolarizedLight,
    ThemeKind::SolarizedDark,
    ThemeKind::MaterialPalenight,
    ThemeKind::Synthwave84,
    ThemeKind::Vesper,
    ThemeKind::Poimandres,
    ThemeKind::Horizon,
    ThemeKind::GeistDark,
    ThemeKind::LinearDark,
    ThemeKind::RadixDark,
];

impl ThemeKind {
    /// Total number of shipped themes.
    pub const COUNT: usize = ALL.len();

    /// Every theme, in picker order.
    pub const fn all() -> &'static [ThemeKind] {
        ALL
    }

    /// Picker name.
    pub fn name(&self) -> &'static str {
        palettes::spec(*self).label
    }

    /// Upstream project the palette came from.
    pub fn source(&self) -> &'static str {
        palettes::spec(*self).source
    }

    /// Picker grouping.
    pub fn family(&self) -> ThemeFamily {
        palettes::spec(*self).family
    }

    /// Whether the theme is dark.
    pub fn is_dark(&self) -> bool {
        palettes::spec(*self).dark
    }

    /// "Dark" / "Light", for UI badges.
    pub fn mode_label(&self) -> &'static str {
        if self.is_dark() {
            "Dark"
        } else {
            "Light"
        }
    }

    /// The next theme in picker order (wraps around).
    pub fn next(&self) -> ThemeKind {
        let idx = ALL.iter().position(|t| t == self).unwrap_or(0);
        ALL[(idx + 1) % ALL.len()]
    }

    /// The previous theme in picker order (wraps around).
    pub fn previous(&self) -> ThemeKind {
        let idx = ALL.iter().position(|t| t == self).unwrap_or(0);
        ALL[(idx + ALL.len() - 1) % ALL.len()]
    }

    /// Expand this theme into the full design-token set.
    pub fn palette(&self) -> Palette {
        Palette::from_spec(&palettes::spec(*self))
    }
}

/// Push a theme into egui's global style. Call this once per theme change.
pub fn apply_theme(ctx: &egui::Context, theme: ThemeKind) -> Palette {
    let p = theme.palette();
    let mut style = (*ctx.style()).clone();
    let mut visuals = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    let key_rounding = Rounding::same(p.key_rounding);

    // --- surfaces, windows & popups -------------------------------------
    visuals.dark_mode = p.is_dark;
    visuals.panel_fill = p.panel_bg;
    visuals.window_fill = p.surface_bg;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.window_rounding = Rounding::same(p.key_rounding + 6.0);
    visuals.menu_rounding = Rounding::same(p.key_rounding + 2.0);
    visuals.window_shadow = Shadow {
        offset: Vec2::new(0.0, 10.0),
        blur: 28.0,
        spread: 0.0,
        color: p.shadow,
    };
    visuals.popup_shadow = Shadow {
        offset: Vec2::new(0.0, 6.0),
        blur: 18.0,
        spread: 0.0,
        color: p.shadow,
    };
    visuals.faint_bg_color = p.elevation;
    visuals.extreme_bg_color = p.surface_bg;
    visuals.code_bg_color = p.key_bg;
    visuals.override_text_color = Some(p.key_text);
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.accent;
    visuals.error_fg_color = p.danger;

    // --- widgets ---------------------------------------------------------
    visuals.widgets.noninteractive.bg_fill = p.panel_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.panel_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.divider);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.muted_text);
    visuals.widgets.noninteractive.rounding = key_rounding;

    visuals.widgets.inactive.bg_fill = p.key_bg;
    visuals.widgets.inactive.weak_bg_fill = p.key_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.key_text);
    visuals.widgets.inactive.rounding = key_rounding;
    visuals.widgets.inactive.expansion = 0.0;

    visuals.widgets.hovered.bg_fill = p.key_hover;
    visuals.widgets.hovered.weak_bg_fill = p.key_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.key_text);
    visuals.widgets.hovered.rounding = key_rounding;
    visuals.widgets.hovered.expansion = 1.0;

    visuals.widgets.active.bg_fill = p.key_active;
    visuals.widgets.active.weak_bg_fill = p.key_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.surface_bg);
    visuals.widgets.active.rounding = key_rounding;
    visuals.widgets.active.expansion = 1.5;

    visuals.widgets.open.bg_fill = p.elevation;
    visuals.widgets.open.weak_bg_fill = p.elevation;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.open.rounding = key_rounding;

    // --- selection & interaction ----------------------------------------
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals.text_cursor.stroke = Stroke::new(1.5_f32, p.accent);

    style.visuals = visuals;
    // Tight, keyboard-like rhythm; keep the 4pt gutter the key rows assume.
    style.spacing.item_spacing = egui::vec2(4.0, 4.0);
    style.spacing.button_padding = egui::vec2(9.0, 4.0);
    ctx.set_style(style);
    p
}

#[cfg(test)]
mod tests {
    use super::tokens::{composite, contrast_ratio, OPAQUE};
    use super::*;
    use crate::theme::palettes;

    /// Must match `gates` in `tools/themes.json`.
    const TEXT_GATE: f32 = 4.5;
    const MUTED_GATE: f32 = 3.0;
    const ACCENT_GATE: f32 = 3.0;

    /// What the panel is rendered on top of before compositing translucent themes.
    const BACKDROP: (u8, u8, u8, u8) = (12, 14, 18, OPAQUE);

    #[test]
    fn theme_count_and_uniqueness() {
        assert_eq!(ThemeKind::all().len(), ThemeKind::COUNT);
        assert_eq!(ThemeKind::COUNT, 56);

        let mut names: Vec<&str> = ThemeKind::all().iter().map(|t| t.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ThemeKind::COUNT, "duplicate theme names");

        for &theme in ThemeKind::all() {
            assert!(!theme.name().is_empty());
            assert!(
                theme.source().len() > 3,
                "{} has no upstream attribution",
                theme.name()
            );
        }
    }

    #[test]
    fn families_partition_every_theme() {
        assert_eq!(ThemeFamily::all().len(), ThemeFamily::COUNT);
        assert_eq!(ThemeFamily::COUNT, 16);
        let total: usize = ThemeFamily::all().iter().map(|f| f.themes().count()).sum();
        assert_eq!(total, ThemeKind::COUNT, "theme is missing from a family");
        for family in ThemeFamily::all() {
            assert!(
                family.themes().count() > 0,
                "{:?} has no themes",
                family
            );
        }
    }

    #[test]
    fn every_theme_meets_wcag_contrast_gates() {
        for &theme in ThemeKind::all() {
            let spec = palettes::spec(theme);
            let panel = composite(spec.bg, BACKDROP);
            let key = composite(spec.key, panel);
            let surface = composite(spec.surface, panel);
            let muted = composite(spec.muted, panel);

            let text_on_key = contrast_ratio(spec.text, key);
            let text_on_surface = contrast_ratio(spec.text, surface);
            let muted_on_panel = contrast_ratio(muted, panel);
            let accent_on_panel = contrast_ratio(spec.accent, panel);

            assert!(
                text_on_key >= TEXT_GATE,
                "{}: text on key = {text_on_key:.2}, need >= {TEXT_GATE}",
                theme.name()
            );
            assert!(
                text_on_surface >= TEXT_GATE,
                "{}: text on surface = {text_on_surface:.2}, need >= {TEXT_GATE}",
                theme.name()
            );
            assert!(
                muted_on_panel >= MUTED_GATE,
                "{}: muted on panel = {muted_on_panel:.2}, need >= {MUTED_GATE}",
                theme.name()
            );
            assert!(
                accent_on_panel >= ACCENT_GATE,
                "{}: accent on panel = {accent_on_panel:.2}, need >= {ACCENT_GATE}",
                theme.name()
            );
        }
    }

    #[test]
    fn palette_matches_theme_mode() {
        for &theme in ThemeKind::all() {
            let palette = theme.palette();
            assert_eq!(palette.is_dark, theme.is_dark(), "{}", theme.name());
            assert!(palette.key_rounding > 0.0);
            // Derived tokens must at least be distinguishable from the base.
            assert_ne!(palette.border, palette.key_text);
            assert_ne!(palette.divider, palette.panel_bg);
        }
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let first = ThemeKind::all()[0];
        let last = *ThemeKind::all().last().unwrap();
        assert_eq!(last.next(), first);
        assert_eq!(first.previous(), last);
        assert_eq!(first.next().previous(), first);
    }

    #[test]
    fn config_json_stays_backwards_compatible() {
        // These names are written into users' config.json files — freeze them.
        let legacy = [
            (ThemeKind::MatteOrbit, "\"MatteOrbit\""),
            (ThemeKind::LiquidGlass, "\"LiquidGlass\""),
            (ThemeKind::SnowdriftPolar, "\"SnowdriftPolar\""),
            (ThemeKind::MaterialExpressive, "\"MaterialExpressive\""),
            (ThemeKind::AmoledBlack, "\"AmoledBlack\""),
            (ThemeKind::CarmineRed, "\"CarmineRed\""),
            (ThemeKind::WarmOchre, "\"WarmOchre\""),
            (ThemeKind::CobaltSlate, "\"CobaltSlate\""),
            (ThemeKind::ChalkWhite, "\"ChalkWhite\""),
            (ThemeKind::BlushLilac, "\"BlushLilac\""),
            (ThemeKind::CottonCandy, "\"CottonCandy\""),
            (ThemeKind::SunsetPeach, "\"SunsetPeach\""),
            (ThemeKind::FreshMint, "\"FreshMint\""),
            (ThemeKind::OceanTeal, "\"OceanTeal\""),
            (ThemeKind::TokyoNight, "\"TokyoNight\""),
            (ThemeKind::CatppuccinMocha, "\"CatppuccinMocha\""),
            (ThemeKind::NordFrost, "\"NordFrost\""),
            (ThemeKind::GruvboxDark, "\"GruvboxDark\""),
            (ThemeKind::DraculaNight, "\"DraculaNight\""),
            (ThemeKind::EmeraldForest, "\"EmeraldForest\""),
            (ThemeKind::SolarizedLight, "\"SolarizedLight\""),
            (ThemeKind::SakuraLight, "\"SakuraLight\""),
        ];
        for (theme, json) in legacy {
            assert_eq!(serde_json::to_string(&theme).unwrap(), json);
            assert_eq!(serde_json::from_str::<ThemeKind>(json).unwrap(), theme);
        }

        for &theme in ThemeKind::all() {
            let encoded = serde_json::to_string(&theme).unwrap();
            let decoded: ThemeKind = serde_json::from_str(&encoded).unwrap();
            assert_eq!(theme, decoded);
        }
    }
}
