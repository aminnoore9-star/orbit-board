use crate::ai_tools::{
    cycle_case, offline_translate, proofread_suggestions, rewrite_tone, Tone, UndoStack,
};
use crate::clipboard::{ClipboardHistory, RetentionPolicy};
use crate::config::{backup_path, AppConfig};
use crate::emoji;
use crate::layouts::{load_custom_layouts, number_row_for, rows_for, CustomLayout, Language, LayerMode};
use crate::marketplace::{DownloadState, ModelMarketplace};
use crate::theme::{apply_theme, Palette, ThemeFamily, ThemeKind};
use crate::translit::{expand_shortcut, phonetic_to_bangla, romaji_to_hiragana};
use crate::typer::Typer;
use crate::voice::{VoiceEngine, VoiceMode};
use egui::{Color32, Pos2, RichText, Rounding, Stroke, Vec2};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ActiveTab {
    Keyboard,
    Emoji,
    Clipboard,
    AiTools,
    Translate,
    Voice,
    Marketplace,
    Settings,
}

struct KeyRipple {
    pos: Pos2,
    born: Instant,
}

pub struct OrbitBoardApp {
    config: AppConfig,
    custom_layouts: Vec<CustomLayout>,
    typer: Typer,
    voice: VoiceEngine,
    clipboard: ClipboardHistory,
    marketplace: ModelMarketplace,
    undo_stack: UndoStack,

    active_tab: ActiveTab,
    layer: LayerMode,
    shift: bool,
    caps_lock: bool,
    translit_buffer: String,
    word_buffer: String,
    emoji_search: String,
    emoji_category_idx: usize,
    ai_draft: String,
    translate_source: String,
    translate_result: String,
    custom_model_input: String,
    new_shortcut_key: String,
    new_shortcut_val: String,

    status: String,
    ripples: Vec<KeyRipple>,
    last_clipboard_poll: SystemTime,
    last_frame: Instant,
    last_theme: Option<ThemeKind>,
    cached_palette: Palette,
    cached_disk_mb: f64,
    last_disk_refresh: Instant,
}

impl OrbitBoardApp {
    pub fn new() -> Self {
        let config = AppConfig::load();
        let custom_layouts = load_custom_layouts(&PathBuf::from("layouts"));
        let mut clipboard = ClipboardHistory::new(100, config.retention);
        for item in &config.pinned_clips {
            clipboard.items.push(item.clone());
        }
        let voice = VoiceEngine::new(
            config.voice_mode,
            config.verbatim_mode,
            config.mute_voice_sound,
            config.cloud_stt_endpoint.clone(),
        );
        let marketplace = ModelMarketplace::new(config.active_model_id.clone());
        let cached_disk_mb = marketplace.total_disk_usage_mb();
        let cached_palette = config.theme.palette();
        let typer = Typer::new();
        let mode_note = if typer.available {
            "Ready · Offline-first"
        } else {
            "Ready · Preview mode (no display injector)"
        };

        Self {
            config,
            custom_layouts,
            typer,
            voice,
            clipboard,
            marketplace,
            undo_stack: UndoStack::new(),
            active_tab: ActiveTab::Keyboard,
            layer: LayerMode::Letters,
            shift: false,
            caps_lock: false,
            translit_buffer: String::new(),
            word_buffer: String::new(),
            emoji_search: String::new(),
            emoji_category_idx: 0,
            ai_draft: String::new(),
            translate_source: String::new(),
            translate_result: String::new(),
            custom_model_input: String::new(),
            new_shortcut_key: String::new(),
            new_shortcut_val: String::new(),
            status: format!("{mode_note} · {} languages", Language::built_in().len()),
            ripples: Vec::new(),
            last_clipboard_poll: SystemTime::now(),
            last_frame: Instant::now(),
            last_theme: None,
            cached_palette,
            cached_disk_mb,
            last_disk_refresh: Instant::now(),
        }
    }

    fn snapshot_draft(&mut self) {
        self.undo_stack.snapshot(&self.typer.draft_mirror);
    }

    fn translit_preview(&self) -> String {
        match self.config.active_language {
            Language::BanglaAvro => phonetic_to_bangla(&self.translit_buffer),
            Language::JapaneseRomaji => romaji_to_hiragana(&self.translit_buffer),
            _ => self.translit_buffer.clone(),
        }
    }

    fn commit_translit(&mut self) {
        if self.translit_buffer.is_empty() {
            return;
        }
        let converted =
            if let Some(exp) = expand_shortcut(&self.translit_buffer, &self.config.shortcuts) {
                exp
            } else {
                self.translit_preview()
            };
        self.snapshot_draft();
        self.typer.type_text(&converted);
        self.status = format!("Typed: {converted}");
        self.translit_buffer.clear();
    }

    fn commit_word_shortcut_if_matched(&mut self) -> bool {
        if let Some(exp) = expand_shortcut(&self.word_buffer, &self.config.shortcuts) {
            for _ in 0..self.word_buffer.chars().count() {
                self.typer.backspace();
            }
            self.typer.type_text(&exp);
            self.status = format!("Shortcut: {} → {}", self.word_buffer, exp);
            self.word_buffer.clear();
            return true;
        }
        self.word_buffer.clear();
        false
    }

    fn cycle_globe_language(&mut self) {
        if self.config.active_language.uses_translit() {
            self.commit_translit();
        }
        self.word_buffer.clear();
        let mut enabled = self.config.enabled_languages.clone();
        if self.config.skip_duplicate_globe {
            let mut dedup = Vec::new();
            for l in enabled {
                if !dedup.contains(&l) {
                    dedup.push(l);
                }
            }
            enabled = dedup;
        }
        if enabled.is_empty() {
            return;
        }
        let current_idx = enabled
            .iter()
            .position(|l| *l == self.config.active_language)
            .unwrap_or(0);
        let next = enabled[(current_idx + 1) % enabled.len()].clone();
        self.status = format!("Language: {}", next.full_name());
        self.config.active_language = next;
    }

    fn insert_text(&mut self, text: &str) {
        self.snapshot_draft();
        self.typer.type_text(text);
        self.clipboard.push(text.to_string());
    }

    fn sync_config_from_runtime(&mut self) {
        self.config.voice_mode = self.voice.mode;
        self.config.verbatim_mode = self.voice.verbatim_mode;
        self.config.mute_voice_sound = self.voice.mute_sound;
        self.config.cloud_stt_endpoint = self.voice.cloud_endpoint.clone();
        self.config.retention = self.clipboard.retention;
        self.config.active_model_id = self.marketplace.active_model_id.clone();
        self.config.pinned_clips = self.clipboard.pinned_items();
        self.config.sanitize();
    }

    fn apply_restored_config(&mut self, mut restored: AppConfig) {
        restored.sanitize();
        self.voice.mode = restored.voice_mode;
        self.voice.verbatim_mode = restored.verbatim_mode;
        self.voice.mute_sound = restored.mute_voice_sound;
        self.voice.cloud_endpoint = restored.cloud_stt_endpoint.clone();
        self.clipboard.retention = restored.retention;
        for item in &restored.pinned_clips {
            if !self.clipboard.items.iter().any(|c| c.text == item.text) {
                self.clipboard.items.push(item.clone());
            }
        }
        self.clipboard.prune_expired();
        self.marketplace.active_model_id = restored.active_model_id.clone();
        self.last_theme = None;
        self.config = restored;
    }

    fn persist_config(&mut self) {
        self.sync_config_from_runtime();
        if let Err(e) = self.config.save() {
            self.status = format!("Save error: {e}");
        } else {
            self.status = "Settings saved locally".to_string();
        }
    }

    fn spawn_ripple(&mut self, pos: Pos2) {
        self.ripples.push(KeyRipple {
            pos,
            born: Instant::now(),
        });
        if self.ripples.len() > 8 {
            self.ripples.remove(0);
        }
    }

    fn draw_ripples(&mut self, ctx: &egui::Context, palette: Palette) {
        self.ripples
            .retain(|r| r.born.elapsed().as_secs_f32() < 0.45);
        if self.ripples.is_empty() {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("orbit_ripples"),
        ));
        for r in &self.ripples {
            let t = r.born.elapsed().as_secs_f32() / 0.45;
            let radius = 8.0 + t * 34.0;
            let alpha = ((1.0 - t) * 140.0) as u8;
            let c = Color32::from_rgba_unmultiplied(
                palette.bubble_color.r(),
                palette.bubble_color.g(),
                palette.bubble_color.b(),
                alpha,
            );
            painter.circle_stroke(r.pos, radius, Stroke::new(2.0_f32, c));
        }
        ctx.request_repaint();
    }
}

impl eframe::App for OrbitBoardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        self.voice.tick(dt);
        if self.voice.is_listening {
            ctx.request_repaint();
        }

        // Poll system clipboard every 1.2s
        if self
            .last_clipboard_poll
            .elapsed()
            .map(|d| d.as_secs_f32() >= 1.2)
            .unwrap_or(false)
        {
            self.clipboard.poll_system();
            self.last_clipboard_poll = SystemTime::now();
        }

        // Only rebuild egui Visuals when the active theme actually changes
        if self.last_theme != Some(self.config.theme) {
            self.cached_palette = apply_theme(ctx, self.config.theme);
            self.last_theme = Some(self.config.theme);
        }
        let palette = self.cached_palette;
        let ui_lang = self.config.ui_lang;

        egui::CentralPanel::default().show(ctx, |ui| {
            // === TOP HEADER BAR ===
            // Tint the header with the active palette so every theme reads as a
            // designed surface rather than a flat window.
            let header_origin = ui.cursor().min;
            let header_width = ui.available_width();
            let header_rect =
                egui::Rect::from_min_size(header_origin, Vec2::new(header_width, 30.0));
            ui.painter().rect_filled(
                header_rect,
                palette.key_rounding + 4.0,
                palette.top_bar_tint,
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("🪐 Orbit Board")
                        .strong()
                        .size(15.0)
                        .color(palette.accent),
                );
                ui.label(
                    RichText::new(format!("• {}", self.config.active_language.label()))
                        .small()
                        .color(palette.muted_text),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mic_color = if self.voice.is_listening {
                        palette.danger
                    } else {
                        palette.action_key_bg
                    };
                    let mic_label = if self.voice.is_listening {
                        ui_lang.s("● Stop", "● বন্ধ")
                    } else {
                        ui_lang.s("🎤 Voice", "🎤 ভয়েস")
                    };
                    let mic_btn = egui::Button::new(RichText::new(mic_label).strong())
                        .fill(mic_color)
                        .rounding(14.0);
                    if ui.add(mic_btn).clicked() {
                        let on = self.voice.toggle();
                        self.status = if on {
                            format!(
                                "Listening ({} · {})",
                                self.voice.mode.label(),
                                self.marketplace.active_model_name()
                            )
                        } else {
                            "Voice typing paused".into()
                        };
                    }

                    if ui
                        .small_button(ui_lang.code())
                        .on_hover_text("Toggle English / বাংলা UI")
                        .clicked()
                    {
                        self.config.ui_lang = self.config.ui_lang.toggle();
                    }
                });
            });

            // === TAB NAVIGATION STRIP ===
            egui::ScrollArea::horizontal()
                .id_salt("tabs_scroll")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let tabs = [
                            (ActiveTab::Keyboard, ui_lang.s("⌨ Keys", "⌨ কিবোর্ড")),
                            (ActiveTab::Emoji, ui_lang.s("😀 Emoji", "😀 ইমোজি")),
                            (ActiveTab::Clipboard, ui_lang.s("📋 Clips", "📋 ক্লিপ")),
                            (ActiveTab::AiTools, ui_lang.s("✨ AI Fix", "✨ এআই")),
                            (ActiveTab::Translate, ui_lang.s("🌐 Translate", "🌐 অনুবাদ")),
                            (ActiveTab::Voice, ui_lang.s("🎙 Voice", "🎙 ভয়েস")),
                            (ActiveTab::Marketplace, ui_lang.s("🛒 Models", "🛒 মডেল")),
                            (ActiveTab::Settings, ui_lang.s("⚙ Settings", "⚙ সেটিংস")),
                        ];
                        for (tab, label) in tabs {
                            let selected = self.active_tab == tab;
                            let btn = egui::Button::new(label)
                                .fill(if selected {
                                    palette.accent_soft
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(if selected {
                                    Stroke::new(1.0_f32, palette.accent)
                                } else {
                                    Stroke::new(0.5_f32, palette.border)
                                })
                                .rounding(12.0);
                            if ui.add(btn).clicked() {
                                self.active_tab = tab;
                            }
                        }
                    });
                });

            // === QUICK EDIT (C/X/V) TOOLBAR ===
            if self.config.show_cxv_bar && self.active_tab == ActiveTab::Keyboard {
                ui.horizontal(|ui| {
                    if ui.small_button(ui_lang.s("Sel All", "সব")).clicked() {
                        self.typer.select_all();
                    }
                    if ui.small_button(ui_lang.s("Copy", "কপি")).clicked() {
                        self.typer.copy();
                        self.clipboard.poll_system();
                    }
                    if ui.small_button(ui_lang.s("Cut", "কাট")).clicked() {
                        self.typer.cut();
                        self.clipboard.poll_system();
                    }
                    if ui.small_button(ui_lang.s("Paste", "পেস্ট")).clicked() {
                        self.typer.paste();
                    }
                    if ui.small_button("↩ Undo").clicked() {
                        if let Some(prev) = self.undo_stack.undo(&self.typer.draft_mirror) {
                            self.typer.draft_mirror = prev.clone();
                            self.ai_draft = prev;
                        }
                        self.typer.undo();
                    }
                    if ui.small_button("↪ Redo").clicked() {
                        if let Some(next) = self.undo_stack.redo(&self.typer.draft_mirror) {
                            self.typer.draft_mirror = next.clone();
                            self.ai_draft = next;
                        }
                        self.typer.redo();
                    }
                    if ui.small_button("Aa Case").clicked() {
                        let cycled = cycle_case(&self.typer.draft_mirror);
                        self.typer.draft_mirror = cycled.clone();
                        self.ai_draft = cycled.clone();
                        self.clipboard.set_system(&cycled);
                        self.status = "Cycled text case & copied".into();
                    }
                    if ui.small_button("◀").clicked() {
                        self.typer.arrow_left();
                    }
                    if ui.small_button("▶").clicked() {
                        self.typer.arrow_right();
                    }
                });
            }

            ui.separator();

            // === MAIN VIEW ===
            match self.active_tab {
                ActiveTab::Keyboard => self.render_keyboard(ui, palette),
                ActiveTab::Emoji => self.render_emoji(ui, palette),
                ActiveTab::Clipboard => self.render_clipboard(ui, palette),
                ActiveTab::AiTools => self.render_ai_tools(ui, palette),
                ActiveTab::Translate => self.render_translate(ui, palette),
                ActiveTab::Voice => self.render_voice(ui, palette),
                ActiveTab::Marketplace => self.render_marketplace(ui, palette),
                ActiveTab::Settings => self.render_settings(ui, palette),
            }

            // === STATUS BAR ===
            ui.add_space(4.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&self.status)
                        .small()
                        .color(palette.muted_text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} • {} · {}",
                            self.config.theme.name(),
                            self.voice.mode.label(),
                            self.marketplace.active_model_name()
                        ))
                        .small()
                        .color(palette.muted_text),
                    );
                });
            });
        });

        self.draw_ripples(ctx, palette);
    }
}

impl OrbitBoardApp {
    fn render_keyboard(&mut self, ui: &mut egui::Ui, palette: Palette) {
        // Scrollable enabled languages bar
        egui::ScrollArea::horizontal()
            .id_salt("lang_pills")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new("🌐").size(14.0))
                        .on_hover_text("Cycle language (Globe key)")
                        .clicked()
                    {
                        self.cycle_globe_language();
                    }
                    let langs = self.config.enabled_languages.clone();
                    for lang in langs {
                        let selected = self.config.active_language == lang;
                        let btn = egui::Button::new(lang.label())
                            .fill(if selected {
                                palette.accent
                            } else {
                                palette.surface_bg
                            })
                            .rounding(12.0);
                        if ui.add(btn).clicked() {
                            if self.config.active_language.uses_translit() {
                                self.commit_translit();
                            }
                            self.word_buffer.clear();
                            self.config.active_language = lang.clone();
                            self.status = format!("Language: {}", lang.full_name());
                        }
                    }
                });
            });

        // Transliteration live preview strip (Avro Phonetic Bangla / Japanese Romaji)
        if self.config.active_language.uses_translit() && !self.translit_buffer.is_empty() {
            let preview = self.translit_preview();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} → {}", self.translit_buffer, preview))
                        .strong()
                        .size(16.0)
                        .color(palette.accent),
                );
                if ui.small_button("Commit").clicked() {
                    self.commit_translit();
                }
                if ui.small_button("Clear").clicked() {
                    self.translit_buffer.clear();
                }
            });
        }

        // Minimized floating voice toolbar when listening
        if self.voice.is_listening {
            let pulse = (self.voice.pulse_phase.sin() * 0.5 + 0.5) * 8.0 + 4.0;
            ui.horizontal(|ui| {
                ui.colored_label(
                    palette.accent,
                    format!("🎙 Listening ({}) {}", self.voice.mode.label(), "●".repeat(((pulse / 3.0) as usize).max(1))),
                );
                if self.voice.verbatim_mode {
                    ui.label(RichText::new("[Verbatim]").small().color(palette.muted_text));
                }
            });
        }

        let key_h = self.config.key_height;
        let avail_w = ui.available_width();
        let effective_shift = self.shift || self.caps_lock;

        // Optional localized number row
        if self.config.show_number_row && self.layer == LayerMode::Letters {
            let nums = number_row_for(&self.config.active_language);
            let kw = ((avail_w - (nums.len() as f32) * 4.0) / nums.len() as f32).max(28.0);
            ui.horizontal(|ui| {
                for key in nums {
                    let btn = egui::Button::new(RichText::new(&key).size(15.0))
                        .min_size(Vec2::new(kw, (key_h * 0.78).max(26.0)))
                        .fill(palette.surface_bg)
                        .rounding(Rounding::same(palette.key_rounding));
                    let resp = ui.add(btn);
                    if resp.clicked() {
                        self.spawn_ripple(resp.rect.center());
                        self.word_buffer.push_str(&key);
                        self.typer.type_text(&key);
                    }
                }
            });
        }

        // Main key rows
        let rows = rows_for(
            &self.config.active_language,
            self.layer,
            effective_shift,
            &self.custom_layouts,
        );
        let is_rtl = self.config.active_language.is_rtl(&self.custom_layouts);

        for (row_idx, row) in rows.into_iter().enumerate() {
            let keys: Vec<String> = if is_rtl {
                row.into_iter().rev().collect()
            } else {
                row
            };
            let count = keys.len().max(1);
            let extra = if row_idx == 2 { 1.0 } else { 0.0 };
            let kw = ((avail_w - (count as f32 + extra + 1.0) * 4.0) / (count as f32 + extra))
                .max(30.0);

            ui.horizontal(|ui| {
                if row_idx == 2 {
                    let shift_label = match self.layer {
                        LayerMode::Letters => {
                            if self.caps_lock {
                                "⇪"
                            } else if self.shift {
                                "⬆"
                            } else {
                                "⇧"
                            }
                        }
                        LayerMode::Symbols => "=\\<",
                        LayerMode::MoreSymbols => "?123",
                    };
                    let btn = egui::Button::new(RichText::new(shift_label).size(16.0))
                        .min_size(Vec2::new(kw * 1.15, key_h))
                        .fill(if effective_shift && self.layer == LayerMode::Letters {
                            palette.accent
                        } else {
                            palette.action_key_bg
                        })
                        .rounding(Rounding::same(palette.key_rounding));
                    if ui.add(btn).clicked() {
                        match self.layer {
                            LayerMode::Letters => {
                                if !self.shift && !self.caps_lock {
                                    self.shift = true;
                                } else if self.shift && !self.caps_lock {
                                    self.caps_lock = true;
                                    self.shift = false;
                                } else {
                                    self.caps_lock = false;
                                    self.shift = false;
                                }
                            }
                            LayerMode::Symbols => self.layer = LayerMode::MoreSymbols,
                            LayerMode::MoreSymbols => self.layer = LayerMode::Symbols,
                        }
                    }
                }

                for key in keys {
                    let btn = egui::Button::new(RichText::new(&key).size(18.0))
                        .min_size(Vec2::new(kw, key_h))
                        .rounding(Rounding::same(palette.key_rounding));
                    let resp = ui.add(btn);
                    if resp.clicked() {
                        self.spawn_ripple(resp.rect.center());
                        if self.config.active_language.uses_translit()
                            && self.layer == LayerMode::Letters
                        {
                            self.translit_buffer.push_str(&key);
                        } else {
                            self.word_buffer.push_str(&key);
                            self.typer.type_text(&key);
                        }
                        if self.shift && !self.caps_lock {
                            self.shift = false;
                        }
                    }
                }
            });
        }

        // Bottom action row: ?123 | Globe | Space | . | Backspace | Enter
        ui.horizontal(|ui| {
            let sym_label = if self.layer == LayerMode::Letters {
                "?123"
            } else {
                "ABC"
            };
            let sym_btn = egui::Button::new(RichText::new(sym_label).strong())
                .min_size(Vec2::new(62.0, key_h))
                .fill(palette.action_key_bg)
                .rounding(Rounding::same(palette.key_rounding));
            if ui.add(sym_btn).clicked() {
                self.layer = if self.layer == LayerMode::Letters {
                    LayerMode::Symbols
                } else {
                    LayerMode::Letters
                };
            }

            let emoji_btn = egui::Button::new("😀")
                .min_size(Vec2::new(42.0, key_h))
                .fill(palette.action_key_bg)
                .rounding(Rounding::same(palette.key_rounding));
            if ui.add(emoji_btn).clicked() {
                self.active_tab = ActiveTab::Emoji;
            }

            let fixed_w = 62.0 + 42.0 + 38.0 + 56.0 + 66.0 + 24.0;
            let space_w = (avail_w - fixed_w).max(120.0);
            let space_btn =
                egui::Button::new(RichText::new(self.config.active_language.full_name()).small())
                    .min_size(Vec2::new(space_w, key_h))
                    .rounding(Rounding::same(palette.key_rounding));
            let s_resp = ui.add(space_btn);
            if s_resp.clicked() {
                self.spawn_ripple(s_resp.rect.center());
                if self.config.active_language.uses_translit() {
                    self.commit_translit();
                } else {
                    self.commit_word_shortcut_if_matched();
                }
                self.typer.type_text(" ");
            }

            let punct = match self.config.active_language {
                Language::BanglaAvro | Language::BanglaProbhat | Language::BanglaJatiyo => "।",
                _ => ".",
            };
            let dot_btn = egui::Button::new(RichText::new(punct).size(18.0))
                .min_size(Vec2::new(38.0, key_h))
                .fill(palette.action_key_bg)
                .rounding(Rounding::same(palette.key_rounding));
            if ui.add(dot_btn).clicked() {
                if self.config.active_language.uses_translit() {
                    self.commit_translit();
                } else {
                    self.commit_word_shortcut_if_matched();
                }
                self.typer.type_text(punct);
            }

            let back_btn = egui::Button::new(RichText::new("⌫").size(18.0))
                .min_size(Vec2::new(56.0, key_h))
                .fill(palette.action_key_bg)
                .rounding(Rounding::same(palette.key_rounding));
            if ui.add(back_btn).clicked() {
                if self.config.active_language.uses_translit() && !self.translit_buffer.is_empty() {
                    self.translit_buffer.pop();
                } else {
                    self.word_buffer.pop();
                    self.typer.backspace();
                }
            }

            let enter_btn = egui::Button::new(RichText::new("↵").size(18.0).strong())
                .min_size(Vec2::new(66.0, key_h))
                .fill(palette.accent)
                .rounding(Rounding::same(palette.key_rounding));
            if ui.add(enter_btn).clicked() {
                if self.config.active_language.uses_translit() {
                    self.commit_translit();
                } else {
                    self.commit_word_shortcut_if_matched();
                }
                self.typer.enter();
            }
        });
    }

    fn render_emoji(&mut self, ui: &mut egui::Ui, _palette: Palette) {
        ui.horizontal(|ui| {
            ui.label("Search:");
            ui.text_edit_singleline(&mut self.emoji_search);
            if ui.small_button("✕").clicked() {
                self.emoji_search.clear();
            }
        });
        let cats = emoji::categories();
        ui.horizontal(|ui| {
            for (idx, cat) in cats.iter().enumerate() {
                if ui
                    .selectable_label(self.emoji_category_idx == idx, cat.name)
                    .clicked()
                {
                    self.emoji_category_idx = idx;
                    self.emoji_search.clear();
                }
            }
        });
        ui.separator();

        let emojis: Vec<&str> = if !self.emoji_search.trim().is_empty() {
            emoji::search(&self.emoji_search)
        } else {
            cats[self.emoji_category_idx.min(cats.len() - 1)]
                .items
                .iter()
                .map(|(e, _)| *e)
                .collect()
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for em in emojis {
                    let btn = egui::Button::new(RichText::new(em).size(22.0))
                        .min_size(Vec2::new(42.0, 40.0));
                    if ui.add(btn).clicked() {
                        self.insert_text(em);
                        self.status = format!("Inserted {em}");
                    }
                }
            });
        });
    }

    fn render_clipboard(&mut self, ui: &mut egui::Ui, palette: Palette) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Clipboard ({}/100)",
                    self.clipboard.items.len()
                ))
                .strong(),
            );
            ui.text_edit_singleline(&mut self.clipboard.search_query);
            if ui.small_button("Clear Unpinned").clicked() {
                self.clipboard.clear_unpinned();
            }
            if ui.small_button("Clear All").clicked() {
                self.clipboard.clear_all();
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Retention:").small().color(palette.muted_text));
            for pol in RetentionPolicy::all() {
                if ui
                    .selectable_label(self.clipboard.retention == *pol, pol.label())
                    .clicked()
                {
                    self.clipboard.retention = *pol;
                    self.clipboard.prune_expired();
                }
            }
        });
        ui.separator();

        let indices = self.clipboard.filtered_indices();
        let mut action_pin: Option<usize> = None;
        let mut action_type: Option<String> = None;
        let mut action_translate: Option<String> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            if indices.is_empty() {
                ui.label(
                    RichText::new("No clips yet. Copy text anywhere or type in Orbit Board.")
                        .color(palette.muted_text),
                );
            }
            for idx in indices {
                let item = &self.clipboard.items[idx];
                ui.horizontal(|ui| {
                    let icon = if item.pinned { "📌" } else { "📍" };
                    if ui.small_button(icon).clicked() {
                        action_pin = Some(idx);
                    }
                    if ui.small_button("🌐").on_hover_text("Translate").clicked() {
                        action_translate = Some(item.text.clone());
                    }
                    let preview: String = item
                        .text
                        .chars()
                        .take(70)
                        .map(|c| if c == '\n' || c == '\r' { '↵' } else { c })
                        .collect();
                    if ui.button(preview).clicked() {
                        action_type = Some(item.text.clone());
                    }
                });
            }
        });

        if let Some(idx) = action_pin {
            self.clipboard.toggle_pin(idx);
        }
        if let Some(t) = action_type {
            self.typer.type_text(&t);
            self.status = "Pasted clip".into();
        }
        if let Some(t) = action_translate {
            self.translate_source = t;
            self.translate_result =
                offline_translate(&self.translate_source, &self.config.translate_target);
            self.active_tab = ActiveTab::Translate;
        }
    }

    fn render_ai_tools(&mut self, ui: &mut egui::Ui, palette: Palette) {
        ui.label(
            RichText::new("✨ PixelBoard AI Writing Assistant (Offline-first + API Ready)")
                .strong(),
        );
        ui.add(
            egui::TextEdit::multiline(&mut self.ai_draft)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("Type or paste text to proofread, fix grammar, or change tone..."),
        );

        ui.horizontal(|ui| {
            ui.label("Tone:");
            for tone in Tone::all() {
                if ui.button(tone.label()).clicked() {
                    self.ai_draft = rewrite_tone(&self.ai_draft, *tone);
                    self.status = format!("Applied {} tone", tone.label());
                }
            }
            if ui.button("Aa Case").clicked() {
                self.ai_draft = cycle_case(&self.ai_draft);
            }
        });

        let chips = proofread_suggestions(&self.ai_draft);
        if !chips.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Suggestions:").small().color(palette.muted_text));
                for chip in chips {
                    if ui.small_button(&chip).clicked() {
                        self.ai_draft = chip;
                    }
                }
            });
        }

        ui.horizontal(|ui| {
            if ui.button("Insert into App").clicked() {
                let text = self.ai_draft.clone();
                self.insert_text(&text);
            }
            if ui.button("Copy").clicked() {
                self.clipboard.set_system(&self.ai_draft);
                self.status = "Copied improved text".into();
            }
            if ui.button("Load Typed Draft").clicked() {
                self.ai_draft = self.typer.draft_mirror.clone();
            }
            if ui.button("Load from Clipboard").clicked() {
                self.clipboard.poll_system();
                if let Some(first) = self.clipboard.items.first() {
                    self.ai_draft = first.text.clone();
                }
            }
        });
    }

    fn render_translate(&mut self, ui: &mut egui::Ui, palette: Palette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("🌐 Unlimited & Clipboard Translate").strong());
            if ui.small_button("Use Clipboard").clicked() {
                self.clipboard.poll_system();
                if let Some(first) = self.clipboard.items.first() {
                    self.translate_source = first.text.clone();
                }
            }
            ui.label("Target:");
            for (code, label) in [("bn", "বাংলা"), ("en", "EN"), ("ar", "العربية"), ("hi", "हिन्दी")] {
                if ui
                    .selectable_label(self.config.translate_target == code, label)
                    .clicked()
                {
                    self.config.translate_target = code.to_string();
                }
            }
        });

        ui.add(
            egui::TextEdit::multiline(&mut self.translate_source)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .hint_text("Try: hello, thank you, how are you, good morning, welcome..."),
        );

        ui.horizontal(|ui| {
            if ui.button("Translate").clicked() {
                self.translate_result =
                    offline_translate(&self.translate_source, &self.config.translate_target);
            }
            if ui.button("Insert").clicked() && !self.translate_result.is_empty() {
                let r = self.translate_result.clone();
                self.insert_text(&r);
            }
            if ui.button("Copy").clicked() && !self.translate_result.is_empty() {
                self.clipboard.set_system(&self.translate_result);
                self.status = "Copied translation".into();
            }
        });

        if !self.translate_result.is_empty() {
            ui.group(|ui| {
                ui.label(
                    RichText::new(&self.translate_result)
                        .size(16.0)
                        .color(palette.accent),
                );
            });
        }
        ui.label(
            RichText::new("Offline dictionary included. Plug in LibreTranslate / Gemini HTTPS API for full neural translation.")
                .small()
                .color(palette.muted_text),
        );
    }

    fn render_voice(&mut self, ui: &mut egui::Ui, palette: Palette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("🎙 Hybrid Online/Offline Voice Typing").strong());
            if ui.button("🛒 Open Model Marketplace").clicked() {
                self.active_tab = ActiveTab::Marketplace;
            }
        });

        ui.horizontal(|ui| {
            ui.label("Mode:");
            for mode in VoiceMode::all() {
                if ui
                    .selectable_label(self.voice.mode == *mode, mode.label())
                    .clicked()
                {
                    self.voice.mode = *mode;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.voice.verbatim_mode, "Verbatim Dictation (keep exact words)");
            ui.checkbox(&mut self.voice.mute_sound, "Mute Voice Sound");
        });

        ui.label(
            RichText::new(format!(
                "Active Local Model: {}  |  Target Lang: {}",
                self.marketplace.active_model_name(),
                self.config.active_language.bcp47()
            ))
            .small()
            .color(palette.accent),
        );

        if self.voice.mode != VoiceMode::OfflineLocal {
            ui.horizontal(|ui| {
                ui.label("Cloud STT URL:");
                ui.text_edit_singleline(&mut self.voice.cloud_endpoint);
            });
            ui.horizontal(|ui| {
                ui.label("API Key (optional):");
                ui.add(egui::TextEdit::singleline(&mut self.voice.cloud_api_key).password(true));
            });
        }

        ui.separator();
        ui.label(RichText::new("Gemini Rambler Dictation Cleaner (Live Test)").strong());
        ui.add(
            egui::TextEdit::singleline(&mut self.voice.demo_input)
                .desired_width(f32::INFINITY)
                .hint_text("Example: um i want tea no wait coffee new line"),
        );
        ui.horizontal(|ui| {
            if ui.button("Clean & Insert").clicked() {
                let raw = self.voice.demo_input.clone();
                let cleaned = self.voice.process_raw_transcript(&raw);
                if !cleaned.is_empty() {
                    self.insert_text(&cleaned);
                    self.status = format!("Dictated: {cleaned}");
                }
            }
            if !self.voice.last_transcript.is_empty() {
                ui.label(
                    RichText::new(format!("Output: {}", self.voice.last_transcript))
                        .color(palette.accent),
                );
            }
        });
    }

    fn render_marketplace(&mut self, ui: &mut egui::Ui, palette: Palette) {
        if self.last_disk_refresh.elapsed().as_secs_f32() >= 2.0 {
            self.cached_disk_mb = self.marketplace.total_disk_usage_mb();
            self.last_disk_refresh = Instant::now();
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new("🛒 ASR Model Marketplace").strong());
            ui.label(
                RichText::new(format!("Disk Used: {:.1} MB", self.cached_disk_mb))
                    .small()
                    .color(palette.accent),
            );
        });
        ui.label(
            RichText::new(format!(
                "Folder: {}",
                self.marketplace.models_dir.display()
            ))
            .small()
            .color(palette.muted_text),
        );

        // Import custom model (.bin / .onnx / .gguf)
        ui.horizontal(|ui| {
            ui.label("Import local:");
            ui.add(
                egui::TextEdit::singleline(&mut self.custom_model_input)
                    .hint_text("/path/to/model.onnx or ggml-model.bin"),
            );
            if ui.button("Import").clicked() {
                let p = PathBuf::from(self.custom_model_input.trim());
                match self.marketplace.import_custom_model(&p) {
                    Ok(_) => { self.custom_model_input.clear(); self.cached_disk_mb = self.marketplace.total_disk_usage_mb(); self.last_disk_refresh = Instant::now(); self.persist_config(); }
                    Err(e) => self.marketplace.status_message = e,
                }
            }
        });

        if !self.marketplace.status_message.is_empty() {
            ui.label(
                RichText::new(&self.marketplace.status_message)
                    .small()
                    .color(palette.accent),
            );
        }

        ui.separator();

        let catalog = self.marketplace.catalog.clone();
        let mut to_download: Option<String> = None;
        let mut to_cancel: Option<String> = None;
        let mut to_delete: Option<String> = None;
        let mut to_activate: Option<String> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            for spec in catalog {
                let installed = self.marketplace.is_installed(&spec);
                let is_active = self.marketplace.active_model_id.as_deref() == Some(&spec.id);
                let dl_state = self.marketplace.download_state(&spec.id);

                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("[{}] {}", spec.family.badge(), spec.name))
                                .strong(),
                        );
                        ui.label(
                            RichText::new(format!("{} MB · {}", spec.size_mb, spec.speed_rating))
                                .small()
                                .color(palette.muted_text),
                        );
                        if is_active {
                            ui.colored_label(palette.accent, "● ACTIVE");
                        }
                    });
                    ui.label(RichText::new(&spec.languages).small());
                    ui.label(
                        RichText::new(&spec.description)
                            .small()
                            .color(palette.muted_text),
                    );

                    ui.horizontal(|ui| match dl_state {
                        DownloadState::Downloading {
                            downloaded_bytes,
                            total_bytes,
                        } => {
                            let pct = if total_bytes > 0 {
                                downloaded_bytes as f32 / total_bytes as f32
                            } else {
                                0.0
                            };
                            ui.add(
                                egui::ProgressBar::new(pct)
                                    .desired_width(180.0)
                                    .text(format!(
                                        "{:.1} / {:.1} MB",
                                        downloaded_bytes as f64 / (1024.0 * 1024.0),
                                        total_bytes as f64 / (1024.0 * 1024.0)
                                    )),
                            );
                            if ui.small_button("Cancel").clicked() {
                                to_cancel = Some(spec.id.clone());
                            }
                            ui.ctx().request_repaint();
                        }
                        DownloadState::Failed(err) => {
                            ui.colored_label(Color32::LIGHT_RED, err);
                            if ui.small_button("Retry").clicked() {
                                to_download = Some(spec.id.clone());
                            }
                        }
                        _ => {
                            if installed {
                                if !is_active && ui.button("Use Active").clicked() {
                                    to_activate = Some(spec.id.clone());
                                }
                                if ui.button("Delete").clicked() {
                                    to_delete = Some(spec.id.clone());
                                }
                            } else if !spec.download_url.is_empty()
                                && ui.button("⬇ Download").clicked()
                            {
                                to_download = Some(spec.id.clone());
                            }
                        }
                    });
                });
            }
        });

        if let Some(id) = to_download {
            self.marketplace.start_download(&id);
        }
        if let Some(id) = to_cancel {
            self.marketplace.cancel_download(&id);
        }
        if let Some(id) = to_delete {
            if let Err(e) = self.marketplace.delete_model(&id) {
                self.marketplace.status_message = e;
            } else {
                self.cached_disk_mb = self.marketplace.total_disk_usage_mb();
                self.last_disk_refresh = Instant::now();
                self.persist_config();
            }
        }
        if let Some(id) = to_activate {
            self.marketplace.set_active(&id);
            self.persist_config();
        }
    }

    /// Pick a theme, preferring one from a different family than the current.
    /// Cheap pseudo-randomness — no extra dependency just to shuffle 56 values.
    fn random_theme(&self) -> ThemeKind {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(0);
        let current = self.config.theme.family();
        let pool: Vec<ThemeKind> = ThemeKind::all()
            .iter()
            .copied()
            .filter(|t| t.family() != current)
            .collect();
        if pool.is_empty() {
            return self.config.theme.next();
        }
        pool[nanos % pool.len()]
    }

    fn render_settings(&mut self, ui: &mut egui::Ui, palette: Palette) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // === THEME GALLERY ===
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "🎨 Themes · {} palettes · {} families",
                        ThemeKind::COUNT,
                        ThemeFamily::COUNT
                    ))
                    .strong(),
                );
                if ui
                    .small_button("◀")
                    .on_hover_text("Previous theme")
                    .clicked()
                {
                    self.config.theme = self.config.theme.previous();
                    self.status = format!("Theme → {}", self.config.theme.name());
                }
                if ui
                    .small_button("▶")
                    .on_hover_text("Next theme")
                    .clicked()
                {
                    self.config.theme = self.config.theme.next();
                    self.status = format!("Theme → {}", self.config.theme.name());
                }
                if ui
                    .small_button("🎲 Surprise me")
                    .on_hover_text("Jump to a random theme from another family")
                    .clicked()
                {
                    let picked = self.random_theme();
                    self.config.theme = picked;
                    self.status = format!("Theme → {}", self.config.theme.name());
                }
            });
            ui.label(
                RichText::new(format!(
                    "Now: {} · {} · ported from {}",
                    self.config.theme.name(),
                    self.config.theme.mode_label(),
                    self.config.theme.source()
                ))
                .small()
                .color(palette.muted_text),
            );
            ui.label(
                RichText::new(
                    "Every palette is checked for WCAG AA contrast in CI (text ≥ 4.5:1). \
                     Full preview: docs/themes.html",
                )
                .small()
                .color(palette.muted_text),
            );
            // Live token strip: accent, semantic colors, surfaces + glow/focus rings.
            let tokens = self.config.theme.palette();
            let strip_width = ui.available_width();
            let (strip, _) =
                ui.allocate_exact_size(Vec2::new(strip_width, 30.0), egui::Sense::hover());
            let painter = ui.painter();
            let cy = strip.center().y;
            let start = strip.left() + 12.0;
            let swatches = [
                tokens.accent,
                tokens.success,
                tokens.danger,
                tokens.key_bg,
                tokens.surface_bg,
                tokens.panel_bg,
            ];
            for (i, swatch) in swatches.iter().enumerate() {
                let center = egui::pos2(start + i as f32 * 22.0, cy);
                painter.circle_filled(center, 7.0, *swatch);
                painter.circle_stroke(center, 7.0, Stroke::new(1.0_f32, tokens.border));
            }
            painter.circle_stroke(
                egui::pos2(start, cy),
                11.5,
                Stroke::new(2.0_f32, tokens.glow),
            );
            painter.circle_stroke(
                egui::pos2(start + 6.0 * 22.0 + 6.0, cy),
                6.0,
                Stroke::new(2.0_f32, tokens.focus_ring),
            );

            for family in ThemeFamily::all() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(family.label()).small().strong());
                    ui.label(
                        RichText::new(family.tagline())
                            .small()
                            .color(palette.muted_text),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    for theme in family.themes() {
                        let selected = self.config.theme == theme;
                        let p = theme.palette();
                        // Each chip is painted in its own palette, so the gallery
                        // previews all themes without a dedicated screenshot pass.
                        let label = if selected {
                            format!("✓ {}", theme.name())
                        } else {
                            format!("● {}", theme.name())
                        };
                        let chip = egui::Button::new(
                            RichText::new(label).small().color(p.key_text),
                        )
                        .fill(if selected { p.accent_soft } else { p.key_bg })
                        .stroke(Stroke::new(
                            if selected { 1.4_f32 } else { 1.0_f32 },
                            if selected { p.accent } else { p.border },
                        ))
                        .rounding(p.key_rounding.min(14.0));
                        if ui
                            .add(chip)
                            .on_hover_text(format!(
                                "{}\n{} theme\npalette: {}",
                                theme.name(),
                                theme.mode_label(),
                                theme.source()
                            ))
                            .clicked()
                        {
                            self.config.theme = theme;
                            self.status = format!("Theme → {}", theme.name());
                        }
                    }
                });
            }

            ui.separator();
            ui.label(RichText::new("⌨ Keyboard & Layout").strong());
            ui.add(egui::Slider::new(&mut self.config.key_height, 30.0..=68.0).text("Key Height"));
            ui.checkbox(&mut self.config.show_number_row, "Show localized number row");
            ui.checkbox(&mut self.config.show_cxv_bar, "Show Quick Edit C/X/V toolbar");
            ui.checkbox(
                &mut self.config.skip_duplicate_globe,
                "Skip duplicate languages on Globe cycle",
            );

            ui.separator();
            ui.label(RichText::new("🌍 Enabled Languages (21+ built-in)").strong());
            ui.horizontal_wrapped(|ui| {
                let mut all_langs = Language::built_in();
                for c in &self.custom_layouts {
                    all_langs.push(Language::Custom(c.id.clone()));
                }
                for lang in all_langs {
                    let mut enabled = self.config.enabled_languages.contains(&lang);
                    if ui.checkbox(&mut enabled, lang.full_name()).changed() {
                        if enabled {
                            if !self.config.enabled_languages.contains(&lang) {
                                self.config.enabled_languages.push(lang);
                            }
                        } else if self.config.enabled_languages.len() > 1 {
                            self.config.enabled_languages.retain(|l| l != &lang);
                            if self.config.active_language == lang {
                                self.config.active_language = self.config.enabled_languages[0].clone();
                            }
                        }
                    }
                }
            });

            ui.separator();
            ui.label(RichText::new("⚡ Text Shortcuts / Snippets").strong());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_shortcut_key).desired_width(80.0).hint_text("/sig"));
                ui.add(egui::TextEdit::singleline(&mut self.new_shortcut_val).hint_text("Expanded text"));
                if ui.button("Add").clicked()
                    && !self.new_shortcut_key.trim().is_empty()
                    && !self.new_shortcut_val.is_empty()
                {
                    self.config.shortcuts.insert(
                        self.new_shortcut_key.trim().to_string(),
                        self.new_shortcut_val.clone(),
                    );
                    self.new_shortcut_key.clear();
                    self.new_shortcut_val.clear();
                }
            });
            let mut remove_key: Option<String> = None;
            let mut keys: Vec<String> = self.config.shortcuts.keys().cloned().collect();
            keys.sort();
            for k in keys {
                if let Some(v) = self.config.shortcuts.get(&k) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{k} → {v}")).small());
                        if ui.small_button("✕").clicked() {
                            remove_key = Some(k.clone());
                        }
                    });
                }
            }
            if let Some(k) = remove_key {
                self.config.shortcuts.remove(&k);
            }

            ui.separator();
            ui.label(RichText::new("💾 Local Backup & Restore").strong());
            ui.horizontal(|ui| {
                if ui.button("Save Settings").clicked() {
                    self.persist_config();
                }
                if ui.button("Export Backup").clicked() {
                    self.sync_config_from_runtime();
                    let path = backup_path();
                    match self.config.export_to(&path) {
                        Ok(_) => self.status = format!("Exported to {}", path.display()),
                        Err(e) => self.status = format!("Export failed: {e}"),
                    }
                }
                if ui.button("Restore Backup").clicked() {
                    let path = backup_path();
                    match AppConfig::import_from(&path) {
                        Ok(restored) => {
                            self.apply_restored_config(restored);
                            self.status = "Backup restored!".into();
                        }
                        Err(e) => self.status = format!("Restore failed: {e}"),
                    }
                }
            });
            ui.label(
                RichText::new("Zero cloud tracking • Apache-2.0 • Cross-platform Rust")
                    .small()
                    .color(palette.muted_text),
            );
        });
    }
}
