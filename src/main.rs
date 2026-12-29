// Hide the black console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai_tools;
mod app;
mod clipboard;
mod config;
mod emoji;
mod i18n;
mod layouts;
mod marketplace;
mod theme;
mod translit;
mod typer;
mod voice;

use app::OrbitBoardApp;
use eframe::egui;
use std::fs;
use std::path::Path;
use std::sync::Arc;

const ICON_RGBA_64: &[u8] = include_bytes!("../assets/icon-64.rgba");

fn load_app_icon() -> Arc<egui::IconData> {
    Arc::new(egui::IconData {
        rgba: ICON_RGBA_64.to_vec(),
        width: 64,
        height: 64,
    })
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Orbit Board")
            .with_icon(load_app_icon())
            .with_inner_size([820.0, 420.0])
            .with_min_inner_size([560.0, 300.0])
            .with_always_on_top()
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Orbit Board",
        options,
        Box::new(|cc| {
            load_multilingual_fonts(&cc.egui_ctx);
            Ok(Box::new(OrbitBoardApp::new()))
        }),
    )
}

/// Automatically registers installed OS fallback fonts so Bangla, Arabic,
/// Devanagari, Cyrillic, CJK, and Emoji render cleanly on Windows, Linux, and macOS.
fn load_multilingual_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let candidates: &[(&str, &str)] = &[
        // Linux
        ("freeserif", "/usr/share/fonts/truetype/freefont/FreeSerif.ttf"),
        ("dejavu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
        ("noto_bn", "/usr/share/fonts/truetype/noto/NotoSansBengali-Regular.ttf"),
        ("noto_ar", "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf"),
        ("noto_dev", "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf"),
        // Windows
        ("win_nirmala", "C:\\Windows\\Fonts\\Nirmala.ttf"),
        ("win_segoe", "C:\\Windows\\Fonts\\segoeui.ttf"),
        ("win_arial", "C:\\Windows\\Fonts\\arial.ttf"),
        // macOS
        ("mac_bangla", "/System/Library/Fonts/Supplemental/Bangla Sangam MN.ttc"),
        ("mac_arial_uni", "/Library/Fonts/Arial Unicode.ttf"),
    ];

    let mut added = Vec::new();
    for (name, path) in candidates {
        let p = Path::new(path);
        if p.exists() {
            if let Ok(bytes) = fs::read(p) {
                fonts
                    .font_data
                    .insert((*name).to_string(), egui::FontData::from_owned(bytes));
                added.push((*name).to_string());
            }
        }
    }

    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        for name in &added {
            family.push(name.clone());
        }
    }
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        for name in &added {
            family.push(name.clone());
        }
    }

    if !added.is_empty() {
        ctx.set_fonts(fonts);
    }
}
