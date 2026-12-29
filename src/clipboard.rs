use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum RetentionPolicy {
    OneHour,
    OneDay,
    SevenDays,
    ThirtyDays,
    #[default]
    Never,
}

impl RetentionPolicy {
    pub fn all() -> &'static [RetentionPolicy] {
        &[
            RetentionPolicy::OneHour,
            RetentionPolicy::OneDay,
            RetentionPolicy::SevenDays,
            RetentionPolicy::ThirtyDays,
            RetentionPolicy::Never,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            RetentionPolicy::OneHour => "1 hour",
            RetentionPolicy::OneDay => "24 hours",
            RetentionPolicy::SevenDays => "7 days",
            RetentionPolicy::ThirtyDays => "30 days",
            RetentionPolicy::Never => "Never (Unlimited)",
        }
    }

    pub fn max_age_secs(&self) -> Option<u64> {
        match self {
            RetentionPolicy::OneHour => Some(3_600),
            RetentionPolicy::OneDay => Some(86_400),
            RetentionPolicy::SevenDays => Some(7 * 86_400),
            RetentionPolicy::ThirtyDays => Some(30 * 86_400),
            RetentionPolicy::Never => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClipItem {
    pub text: String,
    pub pinned: bool,
    pub created_at: u64,
}

/// Extended clipboard history manager inspired by PixelBoard (100 clips)
/// & Orbit Board v2.1.8 (auto-delete Off / Never by default).
pub struct ClipboardHistory {
    pub items: Vec<ClipItem>,
    pub max_items: usize,
    pub retention: RetentionPolicy,
    pub search_query: String,
    sys_clipboard: Option<arboard::Clipboard>,
    last_polled: String,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

const MAX_CLIP_BYTES: usize = 64 * 1024;

impl ClipboardHistory {
    pub fn new(max_items: usize, retention: RetentionPolicy) -> Self {
        Self {
            items: Vec::new(),
            max_items,
            retention,
            search_query: String::new(),
            sys_clipboard: arboard::Clipboard::new().ok(),
            last_polled: String::new(),
        }
    }

    pub fn poll_system(&mut self) {
        if let Some(cb) = self.sys_clipboard.as_mut() {
            if let Ok(text) = cb.get_text() {
                if !text.trim().is_empty() && text.len() <= MAX_CLIP_BYTES && text != self.last_polled
                {
                    self.last_polled = text.clone();
                    self.push(text);
                }
            }
        }
        self.prune_expired();
    }

    pub fn set_system(&mut self, text: &str) {
        self.last_polled = text.to_string();
        if let Some(cb) = self.sys_clipboard.as_mut() {
            let _ = cb.set_text(text.to_string());
        }
    }

    pub fn push(&mut self, text: String) {
        if text.trim().is_empty() || text.len() > MAX_CLIP_BYTES {
            return;
        }
        if let Some(pos) = self.items.iter().position(|i| i.text == text) {
            let mut existing = self.items.remove(pos);
            existing.created_at = now_secs();
            self.items.insert(0, existing);
            return;
        }
        self.items.insert(
            0,
            ClipItem {
                text,
                pinned: false,
                created_at: now_secs(),
            },
        );
        self.trim_overflow();
    }

    fn trim_overflow(&mut self) {
        while self.items.len() > self.max_items {
            if let Some(pos) = self.items.iter().rposition(|i| !i.pinned) {
                self.items.remove(pos);
            } else {
                break;
            }
        }
    }

    pub fn prune_expired(&mut self) {
        if let Some(max_age) = self.retention.max_age_secs() {
            let now = now_secs();
            self.items
                .retain(|i| i.pinned || now.saturating_sub(i.created_at) <= max_age);
        }
    }

    pub fn clear_unpinned(&mut self) {
        self.items.retain(|i| i.pinned);
    }

    pub fn clear_all(&mut self) {
        self.items.clear();
    }

    pub fn toggle_pin(&mut self, index: usize) {
        if let Some(item) = self.items.get_mut(index) {
            item.pinned = !item.pinned;
        }
    }

    pub fn pinned_items(&self) -> Vec<ClipItem> {
        self.items.iter().filter(|i| i.pinned).cloned().collect()
    }

    pub fn filtered_indices(&self) -> Vec<usize> {
        let q = self.search_query.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| q.is_empty() || item.text.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        // Pinned items float to top while preserving relative recency
        indices.sort_by_key(|&i| !self.items[i].pinned);
        indices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clipboard_pin_and_clear() {
        let mut cb = ClipboardHistory::new(2, RetentionPolicy::Never);
        cb.push("first".into());
        cb.push("second".into());
        cb.toggle_pin(1); // pin "first"
        cb.push("third".into()); // should evict "second", keep pinned "first"
        assert_eq!(cb.items.len(), 2);
        assert!(cb.items.iter().any(|i| i.text == "first" && i.pinned));
        cb.clear_unpinned();
        assert_eq!(cb.items.len(), 1);
        assert_eq!(cb.items[0].text, "first");
    }

    #[test]
    fn test_clipboard_rejects_oversized() {
        let mut cb = ClipboardHistory::new(10, RetentionPolicy::Never);
        cb.push("x".repeat(MAX_CLIP_BYTES + 1));
        assert!(cb.items.is_empty());
    }
}
