use crate::clipboard::{ClipItem, RetentionPolicy};
use crate::i18n::UiLang;
use crate::layouts::Language;
use crate::theme::ThemeKind;
use crate::voice::VoiceMode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: ThemeKind,
    pub ui_lang: UiLang,
    pub active_language: Language,
    pub enabled_languages: Vec<Language>,
    pub skip_duplicate_globe: bool,
    pub key_height: f32,
    pub show_number_row: bool,
    pub show_cxv_bar: bool,
    pub retention: RetentionPolicy,
    pub voice_mode: VoiceMode,
    pub verbatim_mode: bool,
    pub mute_voice_sound: bool,
    pub active_model_id: Option<String>,
    pub cloud_stt_endpoint: String,
    pub translate_target: String,
    pub shortcuts: HashMap<String, String>,
    pub pinned_clips: Vec<ClipItem>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut shortcuts = HashMap::new();
        shortcuts.insert("/hi".into(), "আসসালামু আলাইকুম!".into());
        shortcuts.insert("/ty".into(), "Thank you very much!".into());
        shortcuts.insert("/ob".into(), "Sent with Orbit Board 🪐".into());

        Self {
            theme: ThemeKind::MatteOrbit,
            ui_lang: UiLang::English,
            active_language: Language::English,
            enabled_languages: vec![
                Language::English,
                Language::BanglaAvro,
                Language::BanglaProbhat,
                Language::BanglaJatiyo,
                Language::Arabic,
                Language::Hindi,
                Language::Urdu,
                Language::Russian,
                Language::Spanish,
                Language::French,
                Language::German,
                Language::Turkish,
                Language::JapaneseRomaji,
                Language::Korean,
                Language::ChinesePinyin,
            ],
            skip_duplicate_globe: true,
            key_height: 44.0,
            show_number_row: true,
            show_cxv_bar: true,
            retention: RetentionPolicy::Never,
            voice_mode: VoiceMode::HybridAuto,
            verbatim_mode: false,
            mute_voice_sound: false,
            active_model_id: None,
            cloud_stt_endpoint: "https://api.openai.com/v1/audio/transcriptions".into(),
            translate_target: "bn".into(),
            shortcuts,
            pinned_clips: Vec::new(),
        }
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("orbit-board")
        .join("settings.json")
}

pub fn backup_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("orbit-board")
        .join("orbit-board-backup.json")
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        self.key_height = self.key_height.clamp(30.0, 68.0);
        if self.enabled_languages.is_empty() {
            self.enabled_languages.push(Language::English);
        }
        if !self.enabled_languages.contains(&self.active_language) {
            self.active_language = self.enabled_languages[0].clone();
        }
        if self.translate_target.trim().is_empty() {
            self.translate_target = "bn".into();
        }
        if self.cloud_stt_endpoint.trim().is_empty() {
            self.cloud_stt_endpoint = "https://api.openai.com/v1/audio/transcriptions".into();
        }
    }

    pub fn load() -> Self {
        let path = config_path();
        let mut cfg: Self = fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        cfg.sanitize();
        cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        self.export_to(&path)
    }

    /// Writes atomically via a temporary sibling file + rename so crashes never corrupt settings.
    pub fn export_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        if let Err(e) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        Ok(())
    }

    pub fn import_from(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut cfg: Self = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        cfg.sanitize();
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_sanitize() {
        let mut cfg = AppConfig {
            key_height: 999.0,
            enabled_languages: Vec::new(),
            active_language: Language::Arabic,
            translate_target: "".into(),
            cloud_stt_endpoint: "  ".into(),
            ..Default::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.key_height, 68.0);
        assert_eq!(cfg.enabled_languages, vec![Language::English]);
        assert_eq!(cfg.active_language, Language::English);
        assert_eq!(cfg.translate_target, "bn");
        assert!(!cfg.cloud_stt_endpoint.is_empty());
    }
}
