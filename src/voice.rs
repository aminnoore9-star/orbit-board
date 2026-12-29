use crate::ai_tools::rambler_clean;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum VoiceMode {
    #[default]
    HybridAuto,
    OfflineLocal,
    OnlineCloud,
}

impl VoiceMode {
    pub fn all() -> &'static [VoiceMode] {
        &[
            VoiceMode::HybridAuto,
            VoiceMode::OfflineLocal,
            VoiceMode::OnlineCloud,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            VoiceMode::HybridAuto => "Hybrid Auto",
            VoiceMode::OfflineLocal => "Offline Local",
            VoiceMode::OnlineCloud => "Online Cloud",
        }
    }
}

/// Hybrid Online/Offline Voice Typing engine.
/// Integrates Rambler-style natural dictation cleaning, Verbatim toggle,
/// Mute Voice Typing Sound option, and hooks for local models (Whisper/SenseVoice/MMS)
/// or OpenAI/Whisper-compatible HTTPS endpoints.
pub struct VoiceEngine {
    pub is_listening: bool,
    pub mode: VoiceMode,
    pub verbatim_mode: bool,
    pub mute_sound: bool,
    #[allow(dead_code)]
    pub minimized_toolbar: bool,
    pub cloud_endpoint: String,
    pub cloud_api_key: String,
    pub pulse_phase: f32,
    pub last_transcript: String,
    pub demo_input: String,
}

impl VoiceEngine {
    pub fn new(mode: VoiceMode, verbatim_mode: bool, mute_sound: bool, endpoint: String) -> Self {
        Self {
            is_listening: false,
            mode,
            verbatim_mode,
            mute_sound,
            minimized_toolbar: false,
            cloud_endpoint: endpoint,
            cloud_api_key: String::new(),
            pulse_phase: 0.0,
            last_transcript: String::new(),
            demo_input: String::new(),
        }
    }

    pub fn toggle(&mut self) -> bool {
        self.is_listening = !self.is_listening;
        self.is_listening
    }

    pub fn tick(&mut self, dt: f32) {
        if self.is_listening {
            self.pulse_phase = (self.pulse_phase + dt * 5.0) % std::f32::consts::TAU;
        }
    }

    /// Processes captured raw speech text through the Rambler cleaner.
    pub fn process_raw_transcript(&mut self, raw: &str) -> String {
        let cleaned = rambler_clean(raw, self.verbatim_mode);
        self.last_transcript = cleaned.clone();
        cleaned
    }
}
