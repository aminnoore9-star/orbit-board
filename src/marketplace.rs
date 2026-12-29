use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ModelFamily {
    Whisper,
    SenseVoice,
    FunAsrParaformer,
    MetaMms,
    Custom,
}

impl ModelFamily {
    pub fn badge(&self) -> &'static str {
        match self {
            ModelFamily::Whisper => "Whisper",
            ModelFamily::SenseVoice => "SenseVoice",
            ModelFamily::FunAsrParaformer => "FunASR",
            ModelFamily::MetaMms => "Meta MMS",
            ModelFamily::Custom => "Custom",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModelSpec {
    pub id: String,
    pub name: String,
    pub family: ModelFamily,
    pub file_name: String,
    pub size_mb: u64,
    pub languages: String,
    pub speed_rating: &'static str,
    pub description: String,
    pub download_url: String,
}

#[derive(Clone, Debug)]
pub enum DownloadState {
    Idle,
    Downloading {
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    Finished,
    Failed(String),
    Cancelled,
}

struct ActiveDownload {
    downloaded: Arc<AtomicU64>,
    total: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
    error: Arc<std::sync::Mutex<Option<String>>>,
}

/// Real local ASR Model Marketplace manager.
/// Supports browsing Whisper, SenseVoice-Small (Alibaba), Paraformer (FunASR),
/// and Meta MMS models; downloading with live progress & cancel; deleting;
/// importing local model files; and selecting the active offline engine.
pub struct ModelMarketplace {
    pub models_dir: PathBuf,
    pub catalog: Vec<ModelSpec>,
    pub active_model_id: Option<String>,
    downloads: HashMap<String, ActiveDownload>,
    pub status_message: String,
}

impl ModelMarketplace {
    pub fn new(active_model_id: Option<String>) -> Self {
        let models_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("orbit-board")
            .join("models");
        let _ = fs::create_dir_all(&models_dir);

        let catalog = default_catalog();
        Self {
            models_dir,
            catalog,
            active_model_id,
            downloads: HashMap::new(),
            status_message: String::new(),
        }
    }

    pub fn model_path(&self, spec: &ModelSpec) -> PathBuf {
        self.models_dir.join(&spec.file_name)
    }

    pub fn is_installed(&self, spec: &ModelSpec) -> bool {
        let path = self.model_path(spec);
        path.exists() && path.metadata().map(|m| m.len() > 0).unwrap_or(false)
    }

    pub fn installed_size_bytes(&self, spec: &ModelSpec) -> u64 {
        fs::metadata(self.model_path(spec))
            .map(|m| m.len())
            .unwrap_or(0)
    }

    pub fn total_disk_usage_mb(&self) -> f64 {
        let bytes: u64 = self
            .catalog
            .iter()
            .map(|s| self.installed_size_bytes(s))
            .sum();
        bytes as f64 / (1024.0 * 1024.0)
    }

    pub fn download_state(&self, model_id: &str) -> DownloadState {
        let Some(dl) = self.downloads.get(model_id) else {
            return DownloadState::Idle;
        };
        if dl.cancel.load(Ordering::Relaxed) {
            return DownloadState::Cancelled;
        }
        if let Ok(guard) = dl.error.lock() {
            if let Some(err) = guard.as_ref() {
                return DownloadState::Failed(err.clone());
            }
        }
        let downloaded_bytes = dl.downloaded.load(Ordering::Relaxed);
        let total_bytes = dl.total.load(Ordering::Relaxed);
        if dl.done.load(Ordering::Relaxed) {
            DownloadState::Finished
        } else {
            DownloadState::Downloading {
                downloaded_bytes,
                total_bytes,
            }
        }
    }

    pub fn start_download(&mut self, model_id: &str) {
        let Some(spec) = self.catalog.iter().find(|s| s.id == model_id).cloned() else {
            return;
        };
        if self.downloads.contains_key(&spec.id)
            && matches!(self.download_state(&spec.id), DownloadState::Downloading { .. })
        {
            return;
        }
        let _ = fs::create_dir_all(&self.models_dir);
        let dest = self.model_path(&spec);
        let part = dest.with_extension("part");

        let downloaded = Arc::new(AtomicU64::new(0));
        let total = Arc::new(AtomicU64::new(spec.size_mb * 1024 * 1024));
        let cancel = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));

        let dl_handle = ActiveDownload {
            downloaded: Arc::clone(&downloaded),
            total: Arc::clone(&total),
            cancel: Arc::clone(&cancel),
            done: Arc::clone(&done),
            error: Arc::clone(&error),
        };
        self.downloads.insert(spec.id.clone(), dl_handle);
        self.status_message = format!("Downloading {}...", spec.name);

        let url = spec.download_url.clone();
        thread::spawn(move || {
            let result = (|| -> Result<(), String> {
                let agent = ureq::AgentBuilder::new()
                    .timeout_connect(std::time::Duration::from_secs(15))
                    .timeout_read(std::time::Duration::from_secs(60))
                    .build();
                let resp = agent
                    .get(&url)
                    .call()
                    .map_err(|e| format!("Network error: {e}"))?;
                if let Some(len) = resp
                    .header("Content-Length")
                    .and_then(|v| v.parse::<u64>().ok())
                {
                    total.store(len, Ordering::Relaxed);
                }

                let mut reader = resp.into_reader();
                let mut file =
                    File::create(&part).map_err(|e| format!("File create failed: {e}"))?;
                let mut buf = [0u8; 64 * 1024];
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        drop(file);
                        let _ = fs::remove_file(&part);
                        return Ok(());
                    }
                    let n = reader
                        .read(&mut buf)
                        .map_err(|e| format!("Read error: {e}"))?;
                    if n == 0 {
                        break;
                    }
                    file.write_all(&buf[..n])
                        .map_err(|e| format!("Write error: {e}"))?;
                    downloaded.fetch_add(n as u64, Ordering::Relaxed);
                }
                file.flush().map_err(|e| format!("Flush error: {e}"))?;
                drop(file);
                if dest.exists() {
                    let _ = fs::remove_file(&dest);
                }
                fs::rename(&part, &dest).map_err(|e| format!("Finalize failed: {e}"))?;
                Ok(())
            })();

            if let Err(err) = result {
                let _ = fs::remove_file(&part);
                if let Ok(mut guard) = error.lock() {
                    *guard = Some(err);
                }
            }
            done.store(true, Ordering::Relaxed);
        });
    }

    pub fn cancel_download(&mut self, model_id: &str) {
        if let Some(dl) = self.downloads.get(model_id) {
            dl.cancel.store(true, Ordering::Relaxed);
            self.status_message = format!("Cancelled download: {model_id}");
        }
    }

    pub fn delete_model(&mut self, model_id: &str) -> Result<(), String> {
        let Some(spec) = self.catalog.iter().find(|s| s.id == model_id).cloned() else {
            return Err("Model not found".into());
        };
        let path = self.model_path(&spec);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("Delete failed: {e}"))?;
        }
        let part = path.with_extension("part");
        if part.exists() {
            let _ = fs::remove_file(part);
        }
        if self.active_model_id.as_deref() == Some(model_id) {
            self.active_model_id = None;
        }
        self.downloads.remove(model_id);
        self.status_message = format!("Deleted {}", spec.name);
        Ok(())
    }

    pub fn import_custom_model(&mut self, source_path: &Path) -> Result<String, String> {
        if !source_path.is_file() {
            return Err("Please provide a valid existing model file".into());
        }
        let file_name = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| "Invalid filename".to_string())?
            .to_string();
        let dest = self.models_dir.join(&file_name);
        // Prevent truncating the file to 0 bytes if user imports a file already in models_dir
        let same_file = match (fs::canonicalize(source_path), fs::canonicalize(&dest)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        let bytes = if same_file {
            fs::metadata(&dest)
                .map(|m| m.len())
                .map_err(|e| format!("Stat failed: {e}"))?
        } else {
            fs::copy(source_path, &dest).map_err(|e| format!("Copy failed: {e}"))?
        };
        let id = format!("custom-{file_name}");
        if !self.catalog.iter().any(|m| m.id == id) {
            self.catalog.push(ModelSpec {
                id: id.clone(),
                name: format!("Custom: {file_name}"),
                family: ModelFamily::Custom,
                file_name,
                size_mb: (bytes / (1024 * 1024)).max(1),
                languages: "User-supplied".into(),
                speed_rating: "Custom",
                description: "Imported local speech model (.bin / .onnx / .gguf).".into(),
                download_url: String::new(),
            });
        }
        self.active_model_id = Some(id.clone());
        self.status_message = format!("Imported custom model: {id}");
        Ok(id)
    }

    pub fn set_active(&mut self, model_id: &str) {
        self.active_model_id = Some(model_id.to_string());
        if let Some(spec) = self.catalog.iter().find(|s| s.id == model_id) {
            self.status_message = format!("Active offline model: {}", spec.name);
        }
    }

    pub fn active_model_name(&self) -> String {
        self.active_model_id
            .as_deref()
            .and_then(|id| self.catalog.iter().find(|m| m.id == id))
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "None installed".into())
    }
}

pub fn default_catalog() -> Vec<ModelSpec> {
    vec![
        ModelSpec {
            id: "whisper-tiny".into(),
            name: "Whisper Tiny (ggml-tiny.bin)".into(),
            family: ModelFamily::Whisper,
            file_name: "ggml-tiny.bin".into(),
            size_mb: 75,
            languages: "99 langs (incl. EN, BN, AR, HI)".into(),
            speed_rating: "⚡⚡⚡ Ultra Fast",
            description: "Smallest OpenAI Whisper GGML model. Great for low-RAM laptops & quick dictation.".into(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin".into(),
        },
        ModelSpec {
            id: "whisper-base".into(),
            name: "Whisper Base (ggml-base.bin)".into(),
            family: ModelFamily::Whisper,
            file_name: "ggml-base.bin".into(),
            size_mb: 142,
            languages: "99 langs (incl. EN, BN, AR, HI)".into(),
            speed_rating: "⚡⚡ Fast",
            description: "Balanced speed and accuracy for daily offline multilingual typing.".into(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin".into(),
        },
        ModelSpec {
            id: "whisper-small".into(),
            name: "Whisper Small (ggml-small.bin)".into(),
            family: ModelFamily::Whisper,
            file_name: "ggml-small.bin".into(),
            size_mb: 466,
            languages: "99 langs (strong BN/AR)".into(),
            speed_rating: "⚡ Balanced",
            description: "High accuracy for Bangla, Arabic, Hindi & mixed-language voice dictation.".into(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin".into(),
        },
        ModelSpec {
            id: "whisper-large-v3-turbo-q5".into(),
            name: "Whisper Large-v3-Turbo Q5".into(),
            family: ModelFamily::Whisper,
            file_name: "ggml-large-v3-turbo-q5_0.bin".into(),
            size_mb: 574,
            languages: "99 langs (Pro accuracy)".into(),
            speed_rating: "⚡ Pro",
            description: "Near Large-v3 quality at turbo speed in quantized GGML format.".into(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin".into(),
        },
        ModelSpec {
            id: "sensevoice-small".into(),
            name: "SenseVoice-Small (Alibaba)".into(),
            family: ModelFamily::SenseVoice,
            file_name: "sensevoice-small-int8.onnx".into(),
            size_mb: 228,
            languages: "ZH, EN, JA, KO, YUE + fast ASR".into(),
            speed_rating: "⚡⚡⚡ 15x Faster",
            description: "Ultra-fast FunAudioLLM ONNX model with emotion & punctuation detection.".into(),
            download_url: "https://huggingface.co/csukuangfj/sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17/resolve/main/model.int8.onnx".into(),
        },
        ModelSpec {
            id: "funasr-paraformer".into(),
            name: "Paraformer (Alibaba FunASR)".into(),
            family: ModelFamily::FunAsrParaformer,
            file_name: "paraformer-bilingual-int8.onnx".into(),
            size_mb: 160,
            languages: "ZH, EN (real-time streaming)".into(),
            speed_rating: "⚡⚡⚡ Real-time",
            description: "Lightweight non-autoregressive model ideal for instant low-latency dictation.".into(),
            download_url: "https://huggingface.co/csukuangfj/sherpa-onnx-paraformer-zh-2023-09-14/resolve/main/model.int8.onnx".into(),
        },
        ModelSpec {
            id: "meta-mms-1b".into(),
            name: "Meta MMS-1B-All (Import Local ONNX)".into(),
            family: ModelFamily::MetaMms,
            file_name: "mms-1b-all-int8.onnx".into(),
            size_mb: 1180,
            languages: "1,000+ languages (incl. Bangla)".into(),
            speed_rating: "⚡ Wide Lang",
            description: "Meta Massively Multilingual Speech covering 1,000+ languages. Export/convert ONNX locally and use 'Import local' above.".into(),
            download_url: String::new(),
        },
    ]
}
