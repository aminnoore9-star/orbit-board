use egui::{Color32, Rounding, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum ThemeKind {
    // Core Orbit & PixelBoard themes (1-5)
    #[default]
    MatteOrbit,
    LiquidGlass,
    SnowdriftPolar,
    MaterialExpressive,
    AmoledBlack,
    // Nothing OS & Bauhaus editions (6-9)
    CarmineRed,
    WarmOchre,
    CobaltSlate,
    ChalkWhite,
    // PixelBoard / Gboard Pro Pastel & Material You (10-14)
    BlushLilac,
    CottonCandy,
    SunsetPeach,
    FreshMint,
    OceanTeal,
    // Developer & High-Contrast editions (15-22)
    TokyoNight,
    CatppuccinMocha,
    NordFrost,
    GruvboxDark,
    DraculaNight,
    EmeraldForest,
    SolarizedLight,
    SakuraLight,
}

impl ThemeKind {
    pub const COUNT: usize = 22;

    pub fn all() -> &'static [ThemeKind] {
        &[
            ThemeKind::MatteOrbit,
            ThemeKind::LiquidGlass,
            ThemeKind::SnowdriftPolar,
            ThemeKind::MaterialExpressive,
            ThemeKind::AmoledBlack,
            ThemeKind::CarmineRed,
            ThemeKind::WarmOchre,
            ThemeKind::CobaltSlate,
            ThemeKind::ChalkWhite,
            ThemeKind::BlushLilac,
            ThemeKind::CottonCandy,
            ThemeKind::SunsetPeach,
            ThemeKind::FreshMint,
            ThemeKind::OceanTeal,
            ThemeKind::TokyoNight,
            ThemeKind::CatppuccinMocha,
            ThemeKind::NordFrost,
            ThemeKind::GruvboxDark,
            ThemeKind::DraculaNight,
            ThemeKind::EmeraldForest,
            ThemeKind::SolarizedLight,
            ThemeKind::SakuraLight,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            ThemeKind::MatteOrbit => "Matte Orbit (Nothing)",
            ThemeKind::LiquidGlass => "Liquid Glass",
            ThemeKind::SnowdriftPolar => "Snowdrift Polar",
            ThemeKind::MaterialExpressive => "Material 3 Expressive",
            ThemeKind::AmoledBlack => "AMOLED Black",
            ThemeKind::CarmineRed => "Carmine Red",
            ThemeKind::WarmOchre => "Warm Ochre",
            ThemeKind::CobaltSlate => "Cobalt Slate",
            ThemeKind::ChalkWhite => "Chalk White",
            ThemeKind::BlushLilac => "Blush Lilac",
            ThemeKind::CottonCandy => "Cotton Candy",
            ThemeKind::SunsetPeach => "Sunset Peach",
            ThemeKind::FreshMint => "Fresh Mint",
            ThemeKind::OceanTeal => "Ocean Teal",
            ThemeKind::TokyoNight => "Tokyo Night",
            ThemeKind::CatppuccinMocha => "Catppuccin Mocha",
            ThemeKind::NordFrost => "Nord Frost",
            ThemeKind::GruvboxDark => "Gruvbox Dark",
            ThemeKind::DraculaNight => "Dracula Night",
            ThemeKind::EmeraldForest => "Emerald Forest",
            ThemeKind::SolarizedLight => "Solarized Light",
            ThemeKind::SakuraLight => "Sakura Light",
        }
    }

    pub fn palette(&self) -> Palette {
        match self {
            ThemeKind::MatteOrbit => Palette::dark(
                Color32::from_rgb(15, 16, 19),
                Color32::from_rgb(24, 26, 31),
                Color32::from_rgb(33, 36, 43),
                Color32::from_rgb(48, 52, 62),
                Color32::from_rgb(215, 25, 32),
                Color32::from_rgb(244, 245, 248),
                Color32::from_rgb(150, 155, 168),
                10.0,
            ),
            ThemeKind::LiquidGlass => Palette {
                is_dark: true,
                panel_bg: Color32::from_rgba_unmultiplied(20, 29, 46, 232),
                surface_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                key_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 32),
                key_hover: Color32::from_rgba_unmultiplied(150, 210, 255, 65),
                key_active: Color32::from_rgba_unmultiplied(110, 185, 255, 160),
                action_key_bg: Color32::from_rgba_unmultiplied(130, 165, 220, 48),
                key_text: Color32::from_rgb(240, 248, 255),
                muted_text: Color32::from_rgb(176, 202, 230),
                accent: Color32::from_rgb(112, 196, 255),
                accent_soft: Color32::from_rgba_unmultiplied(112, 196, 255, 52),
                border: Color32::from_rgba_unmultiplied(210, 235, 255, 78),
                key_rounding: 14.0,
                bubble_color: Color32::from_rgba_unmultiplied(140, 215, 255, 110),
            },
            ThemeKind::SnowdriftPolar => Palette::light(
                Color32::from_rgb(235, 242, 250),
                Color32::from_rgb(220, 232, 245),
                Color32::from_rgb(252, 254, 255),
                Color32::from_rgb(212, 229, 247),
                Color32::from_rgb(38, 118, 210),
                Color32::from_rgb(24, 36, 52),
                Color32::from_rgb(84, 106, 130),
                12.0,
            ),
            ThemeKind::MaterialExpressive => Palette::dark(
                Color32::from_rgb(24, 22, 32),
                Color32::from_rgb(36, 33, 48),
                Color32::from_rgb(47, 43, 62),
                Color32::from_rgb(69, 62, 92),
                Color32::from_rgb(192, 166, 255),
                Color32::from_rgb(245, 240, 255),
                Color32::from_rgb(184, 173, 208),
                16.0,
            ),
            ThemeKind::AmoledBlack => Palette::dark(
                Color32::from_rgb(0, 0, 0),
                Color32::from_rgb(10, 10, 12),
                Color32::from_rgb(18, 18, 22),
                Color32::from_rgb(36, 36, 44),
                Color32::from_rgb(0, 214, 160),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(142, 146, 156),
                10.0,
            ),
            ThemeKind::CarmineRed => Palette::dark(
                Color32::from_rgb(20, 14, 15),
                Color32::from_rgb(34, 20, 22),
                Color32::from_rgb(48, 26, 29),
                Color32::from_rgb(72, 34, 38),
                Color32::from_rgb(229, 37, 42),
                Color32::from_rgb(250, 240, 240),
                Color32::from_rgb(186, 145, 148),
                10.0,
            ),
            ThemeKind::WarmOchre => Palette::dark(
                Color32::from_rgb(24, 21, 16),
                Color32::from_rgb(38, 33, 24),
                Color32::from_rgb(52, 45, 32),
                Color32::from_rgb(72, 62, 42),
                Color32::from_rgb(226, 180, 56),
                Color32::from_rgb(252, 246, 232),
                Color32::from_rgb(184, 168, 134),
                10.0,
            ),
            ThemeKind::CobaltSlate => Palette::dark(
                Color32::from_rgb(15, 20, 28),
                Color32::from_rgb(24, 32, 46),
                Color32::from_rgb(33, 44, 62),
                Color32::from_rgb(48, 64, 88),
                Color32::from_rgb(66, 132, 214),
                Color32::from_rgb(235, 242, 252),
                Color32::from_rgb(142, 162, 190),
                11.0,
            ),
            ThemeKind::ChalkWhite => Palette::light(
                Color32::from_rgb(234, 230, 225),
                Color32::from_rgb(222, 216, 209),
                Color32::from_rgb(248, 246, 242),
                Color32::from_rgb(212, 205, 198),
                Color32::from_rgb(215, 25, 32),
                Color32::from_rgb(28, 26, 24),
                Color32::from_rgb(108, 102, 95),
                10.0,
            ),
            ThemeKind::BlushLilac => Palette::light(
                Color32::from_rgb(243, 235, 248),
                Color32::from_rgb(232, 220, 242),
                Color32::from_rgb(253, 249, 255),
                Color32::from_rgb(224, 208, 238),
                Color32::from_rgb(158, 92, 210),
                Color32::from_rgb(48, 30, 62),
                Color32::from_rgb(122, 96, 140),
                15.0,
            ),
            ThemeKind::CottonCandy => Palette::light(
                Color32::from_rgb(250, 238, 245),
                Color32::from_rgb(236, 224, 242),
                Color32::from_rgb(255, 250, 253),
                Color32::from_rgb(242, 214, 234),
                Color32::from_rgb(228, 102, 168),
                Color32::from_rgb(56, 30, 48),
                Color32::from_rgb(138, 96, 122),
                16.0,
            ),
            ThemeKind::SunsetPeach => Palette::light(
                Color32::from_rgb(252, 240, 232),
                Color32::from_rgb(244, 224, 212),
                Color32::from_rgb(255, 250, 246),
                Color32::from_rgb(246, 214, 196),
                Color32::from_rgb(230, 108, 58),
                Color32::from_rgb(58, 34, 24),
                Color32::from_rgb(142, 102, 82),
                14.0,
            ),
            ThemeKind::FreshMint => Palette::light(
                Color32::from_rgb(232, 246, 240),
                Color32::from_rgb(214, 238, 228),
                Color32::from_rgb(248, 254, 251),
                Color32::from_rgb(202, 232, 218),
                Color32::from_rgb(28, 162, 118),
                Color32::from_rgb(22, 52, 42),
                Color32::from_rgb(82, 126, 110),
                14.0,
            ),
            ThemeKind::OceanTeal => Palette::dark(
                Color32::from_rgb(12, 24, 28),
                Color32::from_rgb(18, 36, 42),
                Color32::from_rgb(26, 48, 56),
                Color32::from_rgb(38, 68, 78),
                Color32::from_rgb(42, 196, 190),
                Color32::from_rgb(232, 250, 250),
                Color32::from_rgb(138, 184, 186),
                12.0,
            ),
            ThemeKind::TokyoNight => Palette::dark(
                Color32::from_rgb(26, 27, 38),
                Color32::from_rgb(36, 40, 59),
                Color32::from_rgb(45, 50, 74),
                Color32::from_rgb(65, 72, 104),
                Color32::from_rgb(122, 162, 247),
                Color32::from_rgb(192, 202, 245),
                Color32::from_rgb(134, 146, 192),
                10.0,
            ),
            ThemeKind::CatppuccinMocha => Palette::dark(
                Color32::from_rgb(30, 30, 46),
                Color32::from_rgb(40, 40, 58),
                Color32::from_rgb(49, 50, 68),
                Color32::from_rgb(69, 71, 90),
                Color32::from_rgb(203, 166, 247),
                Color32::from_rgb(205, 214, 244),
                Color32::from_rgb(147, 153, 178),
                12.0,
            ),
            ThemeKind::NordFrost => Palette::dark(
                Color32::from_rgb(46, 52, 64),
                Color32::from_rgb(59, 66, 82),
                Color32::from_rgb(67, 76, 94),
                Color32::from_rgb(76, 86, 106),
                Color32::from_rgb(136, 192, 208),
                Color32::from_rgb(236, 239, 244),
                Color32::from_rgb(174, 186, 202),
                10.0,
            ),
            ThemeKind::GruvboxDark => Palette::dark(
                Color32::from_rgb(40, 40, 40),
                Color32::from_rgb(50, 48, 47),
                Color32::from_rgb(60, 56, 54),
                Color32::from_rgb(80, 73, 69),
                Color32::from_rgb(250, 189, 47),
                Color32::from_rgb(235, 219, 178),
                Color32::from_rgb(168, 153, 132),
                9.0,
            ),
            ThemeKind::DraculaNight => Palette::dark(
                Color32::from_rgb(40, 42, 54),
                Color32::from_rgb(52, 55, 70),
                Color32::from_rgb(68, 71, 90),
                Color32::from_rgb(90, 94, 118),
                Color32::from_rgb(255, 121, 198),
                Color32::from_rgb(248, 248, 242),
                Color32::from_rgb(168, 174, 204),
                12.0,
            ),
            ThemeKind::EmeraldForest => Palette::dark(
                Color32::from_rgb(14, 22, 18),
                Color32::from_rgb(22, 34, 28),
                Color32::from_rgb(30, 46, 38),
                Color32::from_rgb(44, 66, 54),
                Color32::from_rgb(52, 211, 153),
                Color32::from_rgb(234, 250, 242),
                Color32::from_rgb(140, 176, 158),
                11.0,
            ),
            ThemeKind::SolarizedLight => Palette::light(
                Color32::from_rgb(253, 246, 227),
                Color32::from_rgb(238, 232, 213),
                Color32::from_rgb(255, 251, 238),
                Color32::from_rgb(228, 222, 200),
                Color32::from_rgb(38, 139, 210),
                Color32::from_rgb(7, 54, 66),
                Color32::from_rgb(101, 123, 131),
                10.0,
            ),
            ThemeKind::SakuraLight => Palette::light(
                Color32::from_rgb(254, 242, 246),
                Color32::from_rgb(248, 226, 234),
                Color32::from_rgb(255, 252, 253),
                Color32::from_rgb(246, 214, 226),
                Color32::from_rgb(222, 82, 126),
                Color32::from_rgb(66, 32, 46),
                Color32::from_rgb(148, 102, 118),
                15.0,
            ),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub is_dark: bool,
    pub panel_bg: Color32,
    pub surface_bg: Color32,
    pub key_bg: Color32,
    pub key_hover: Color32,
    pub key_active: Color32,
    pub action_key_bg: Color32,
    pub key_text: Color32,
    pub muted_text: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub border: Color32,
    pub key_rounding: f32,
    pub bubble_color: Color32,
}

impl Palette {
    #[allow(clippy::too_many_arguments)]
    fn dark(
        panel_bg: Color32,
        surface_bg: Color32,
        key_bg: Color32,
        key_hover: Color32,
        accent: Color32,
        key_text: Color32,
        muted_text: Color32,
        key_rounding: f32,
    ) -> Self {
        Self {
            is_dark: true,
            panel_bg,
            surface_bg,
            key_bg,
            key_hover,
            key_active: accent,
            action_key_bg: surface_bg,
            key_text,
            muted_text,
            accent,
            accent_soft: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 48),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
            key_rounding,
            bubble_color: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 110),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn light(
        panel_bg: Color32,
        surface_bg: Color32,
        key_bg: Color32,
        key_hover: Color32,
        accent: Color32,
        key_text: Color32,
        muted_text: Color32,
        key_rounding: f32,
    ) -> Self {
        Self {
            is_dark: false,
            panel_bg,
            surface_bg,
            key_bg,
            key_hover,
            key_active: accent,
            action_key_bg: surface_bg,
            key_text,
            muted_text,
            accent,
            accent_soft: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 42),
            border: Color32::from_rgba_unmultiplied(40, 48, 62, 42),
            key_rounding,
            bubble_color: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 95),
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: ThemeKind) -> Palette {
    let p = theme.palette();
    let mut style = (*ctx.style()).clone();
    let mut visuals = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.panel_bg;
    visuals.window_fill = p.surface_bg;
    visuals.extreme_bg_color = p.surface_bg;
    visuals.override_text_color = Some(p.key_text);

    visuals.widgets.inactive.bg_fill = p.key_bg;
    visuals.widgets.inactive.weak_bg_fill = p.key_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.rounding = Rounding::same(p.key_rounding);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.key_text);

    visuals.widgets.hovered.bg_fill = p.key_hover;
    visuals.widgets.hovered.weak_bg_fill = p.key_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
    visuals.widgets.hovered.rounding = Rounding::same(p.key_rounding);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.key_text);

    visuals.widgets.active.bg_fill = p.key_active;
    visuals.widgets.active.weak_bg_fill = p.key_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, p.accent);
    visuals.widgets.active.rounding = Rounding::same(p.key_rounding);

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(4.0, 4.0);
    ctx.set_style(style);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_22_themes() {
        assert_eq!(ThemeKind::all().len(), ThemeKind::COUNT);
        assert_eq!(ThemeKind::COUNT, 22);
    }
}
