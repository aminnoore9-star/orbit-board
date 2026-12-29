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
    pub fn themes(&self) -> Vec<ThemeKind> {
        let family = *self;
        ALL.iter().copied().filter(|t| t.family() == family).collect()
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
    pub fn all() -> &'static [ThemeKind] {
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

    visuals.panel_fill = p.panel_bg;
    visuals.window_fill = p.surface_bg;
    visuals.extreme_bg_color = p.surface_bg;
    visuals.override_text_color = Some(p.key_text);

    visuals.widgets.inactive.bg_fill = p.key_bg;
    visuals.widgets.inactive.weak_bg_fill = p.key_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.rounding = key_rounding;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.key_text);

    visuals.widgets.hovered.bg_fill = p.key_hover;
    visuals.widgets.hovered.weak_bg_fill = p.key_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
    visuals.widgets.hovered.rounding = key_rounding;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.key_text);

    visuals.widgets.active.bg_fill = p.key_active;
    visuals.widgets.active.weak_bg_fill = p.key_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, p.accent);
    visuals.widgets.active.rounding = key_rounding;

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(4.0, 4.0);
    ctx.set_style(style);
    p
}

