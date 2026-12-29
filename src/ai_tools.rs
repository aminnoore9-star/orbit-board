use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tone {
    Professional,
    Casual,
    Concise,
    Emotive,
}

impl Tone {
    pub fn all() -> &'static [Tone] {
        &[Tone::Professional, Tone::Casual, Tone::Concise, Tone::Emotive]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Tone::Professional => "Professional",
            Tone::Casual => "Casual",
            Tone::Concise => "Concise",
            Tone::Emotive => "Emotive",
        }
    }
}

/// Gemini Rambler-inspired natural voice dictation cleaner.
/// Strips fillers/stutters, handles self-corrections, executes voice punctuation commands,
/// and applies smart capitalization/punctuation unless `verbatim` is enabled.
pub fn rambler_clean(raw: &str, verbatim: bool) -> String {
    if verbatim {
        return raw.trim().to_string();
    }

    // Apply voice commands first
    let mut text = raw
        .replace(" new line", "\n")
        .replace(" নতুন লাইন", "\n")
        .replace(" period", ".")
        .replace(" দাঁড়ি", "।")
        .replace(" comma", ",")
        .replace(" question mark", "?")
        .replace(" exclamation mark", "!");

    // Self-correction handling ("no wait", "actually", "i mean")
    // Slice on `lower` itself to avoid byte-index mismatch when Unicode lowercasing
    // changes byte length (e.g., Turkish 'İ' -> "i\u{307}").
    for marker in [" no wait ", " wait no ", " actually ", " i mean ", " না মানে "] {
        let lower = text.to_lowercase();
        if let Some(idx) = lower.rfind(marker) {
            let after = lower[idx + marker.len()..].trim();
            if !after.is_empty() {
                text = after.to_string();
            }
        }
    }

    // Strip filler words
    let fillers = [
        "um", "umm", "uh", "uhh", "ah", "ahh", "er", "erm", "মানে", "আহ", "উম",
    ];
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| {
            let clean = w
                .trim_matches(|c: char| c.is_ascii_punctuation())
                .to_lowercase();
            !fillers.contains(&clean.as_str())
        })
        .collect();

    let mut out = words.join(" ");
    if out.is_empty() {
        return out;
    }

    // Capitalize first ASCII letter
    let mut chars = out.chars();
    if let Some(first) = chars.next() {
        if first.is_ascii_lowercase() {
            out = format!("{}{}", first.to_ascii_uppercase(), chars.as_str());
        }
    }

    // Auto-punctuate sentence ending
    if let Some(last) = out.chars().last() {
        if !matches!(last, '.' | '!' | '?' | '।' | '؟' | '\n') {
            out.push('.');
        }
    }

    out
}

/// Returns interactive proofreading suggestion chips for a draft.
pub fn proofread_suggestions(text: &str) -> Vec<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut suggestions = Vec::new();
    let cleaned = rambler_clean(trimmed, false);
    if cleaned != trimmed {
        suggestions.push(cleaned);
    }

    // Common typo / casing fixes
    let fixed_i = trimmed
        .split_whitespace()
        .map(|w| match w {
            "i" => "I",
            "dont" | "don;t" => "don't",
            "cant" => "can't",
            "wont" => "won't",
            "im" => "I'm",
            "teh" => "the",
            "recieve" => "receive",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ");
    if fixed_i != trimmed && !suggestions.contains(&fixed_i) {
        suggestions.push(fixed_i);
    }

    if suggestions.is_empty() {
        suggestions.push(trimmed.to_string());
    }
    suggestions
}

/// Rewrites text in a target tone locally (offline-safe).
pub fn rewrite_tone(text: &str, tone: Tone) -> String {
    let base = proofread_suggestions(text)
        .into_iter()
        .next()
        .unwrap_or_else(|| text.trim().to_string());
    if base.is_empty() {
        return base;
    }
    match tone {
        Tone::Professional => base
            .replace("hey", "Hello")
            .replace("Hey", "Hello")
            .replace("thanks", "Thank you")
            .replace("can't", "cannot")
            .replace("won't", "will not")
            .replace("ASAP", "at your earliest convenience"),
        Tone::Casual => base
            .replace("Hello", "Hey")
            .replace("Thank you", "Thanks")
            .replace("cannot", "can't")
            .replace("will not", "won't")
            .trim_end_matches('.')
            .to_string(),
        Tone::Concise => {
            let words: Vec<&str> = base
                .split_whitespace()
                .filter(|w| {
                    !matches!(
                        w.to_lowercase().as_str(),
                        "very" | "really" | "just" | "basically" | "actually"
                    )
                })
                .collect();
            words.join(" ")
        }
        Tone::Emotive => {
            let clean = base.trim_end_matches('.');
            format!("{clean}! ✨")
        }
    }
}

/// Cycles text between lowercase -> UPPERCASE -> Title Case.
pub fn cycle_case(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let has_upper = text.chars().any(|c| c.is_uppercase());
    let has_lower = text.chars().any(|c| c.is_lowercase());
    if has_lower && !has_upper {
        text.to_uppercase()
    } else if has_upper && !has_lower {
        text.split_whitespace()
            .map(|w| {
                let mut ch = w.chars();
                match ch.next() {
                    Some(f) => format!("{}{}", f.to_uppercase(), ch.as_str().to_lowercase()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        text.to_lowercase()
    }
}

/// Offline starter translation dictionary (EN / BN / AR / HI) for instant privacy-first preview.
/// Full unlimited online translation can be wired to any LibreTranslate/Gemini/custom HTTPS API.
pub fn offline_translate(text: &str, target_lang: &str) -> String {
    let trimmed = text.trim();
    let key = trimmed.to_lowercase();
    let table: &[(&str, &str, &str, &str)] = &[
        ("hello", "হ্যালো", "مرحبا", "नमस्ते"),
        ("thank you", "ধন্যবাদ", "شكرا لك", "धन्यवाद"),
        ("how are you", "আপনি কেমন আছেন?", "كيف حالك؟", "आप कैसे हैं?"),
        ("good morning", "সুপ্রভাত", "صباح الخير", "सुप्रभात"),
        ("good night", "শুভ রাত্রি", "تصبح على خير", "शुभ रात्रि"),
        ("yes", "হ্যাঁ", "نعم", "हाँ"),
        ("no", "না", "لا", "नहीं"),
        ("sorry", "দুঃখিত", "آسف", "माफ़ कीजिए"),
        ("welcome", "স্বাগতম", "أهلا وسهلا", "स्वागत है"),
        ("i love bangla", "আমি বাংলা ভালোবাসি", "أحب البنغالية", "मुझे बांग्ला पसंद है"),
    ];

    for (en, bn, ar, hi) in table {
        if key == *en || trimmed == *bn || trimmed == *ar || trimmed == *hi {
            return match target_lang {
                "en" => (*en).to_string(),
                "bn" => (*bn).to_string(),
                "ar" => (*ar).to_string(),
                "hi" => (*hi).to_string(),
                _ => (*en).to_string(),
            };
        }
    }

    format!("[{target_lang}] {trimmed}")
}

const MAX_UNDO_DEPTH: usize = 500;

/// Deep Undo/Redo history stack bounded at 500 snapshots to avoid unbounded memory growth.
pub struct UndoStack {
    undo: std::collections::VecDeque<String>,
    redo: std::collections::VecDeque<String>,
}

impl UndoStack {
    pub fn new() -> Self {
        Self {
            undo: std::collections::VecDeque::new(),
            redo: std::collections::VecDeque::new(),
        }
    }

    pub fn snapshot(&mut self, state: &str) {
        if self.undo.back().map(String::as_str) != Some(state) {
            if self.undo.len() >= MAX_UNDO_DEPTH {
                self.undo.pop_front();
            }
            self.undo.push_back(state.to_string());
            self.redo.clear();
        }
    }

    pub fn undo(&mut self, current: &str) -> Option<String> {
        let prev = self.undo.pop_back()?;
        if self.redo.len() >= MAX_UNDO_DEPTH {
            self.redo.pop_front();
        }
        self.redo.push_back(current.to_string());
        Some(prev)
    }

    pub fn redo(&mut self, current: &str) -> Option<String> {
        let next = self.redo.pop_back()?;
        if self.undo.len() >= MAX_UNDO_DEPTH {
            self.undo.pop_front();
        }
        self.undo.push_back(current.to_string());
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rambler_clean() {
        assert_eq!(rambler_clean("um hello uh world", false), "Hello world.");
        assert_eq!(
            rambler_clean("i want tea no wait coffee", false),
            "Coffee."
        );
        assert_eq!(rambler_clean("um raw", true), "um raw");
        // Must not panic when Unicode lowercasing expands byte length (Turkish dotted İ)
        assert_eq!(rambler_clean("İstanbul no wait ankara", false), "Ankara.");
        assert_eq!(rambler_clean("um ah uh", false), "");
    }

    #[test]
    fn test_cycle_case() {
        assert_eq!(cycle_case("hello world"), "HELLO WORLD");
        assert_eq!(cycle_case("HELLO WORLD"), "Hello World");
        assert_eq!(cycle_case("Hello World"), "hello world");
    }

    #[test]
    fn test_offline_translate() {
        assert_eq!(offline_translate("thank you", "bn"), "ধন্যবাদ");
        assert_eq!(offline_translate("hello", "ar"), "مرحبا");
        assert_eq!(offline_translate("ধন্যবাদ", "en"), "thank you");
    }

    #[test]
    fn test_undo_stack_bounded() {
        let mut stack = UndoStack::new();
        for i in 0..(MAX_UNDO_DEPTH + 20) {
            stack.snapshot(&format!("s{i}"));
        }
        assert!(stack.undo.len() <= MAX_UNDO_DEPTH);
        let prev = stack.undo("latest").unwrap();
        assert_eq!(prev, format!("s{}", MAX_UNDO_DEPTH + 19));
        let next = stack.redo(&prev).unwrap();
        assert_eq!(next, "latest");
    }
}
