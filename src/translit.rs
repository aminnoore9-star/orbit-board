use std::collections::HashMap;

/// Upgraded Avro-style Bengali phonetic converter in pure Rust.
/// Properly distinguishes independent vowels (অ, আ, ই, ঈ, উ, ঊ, এ, ঐ, ও, ঔ)
/// vs medial vowel signs / kars (া, ি, ী, ু, ূ, ৃ, ে, ৈ, ো, ৌ),
/// handles aspirated consonants, conjunct hasanta rules, and Bengali digits.
pub fn phonetic_to_bangla(input: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut prev_was_consonant = false;

    while i < chars.len() {
        // 3-char patterns first
        let three = if i + 2 < chars.len() {
            format!("{}{}{}", chars[i], chars[i + 1], chars[i + 2])
        } else {
            String::new()
        };

        if let Some((bn, is_cons)) = match three.as_str() {
            "rri" => Some((if prev_was_consonant { "ৃ" } else { "ঋ" }, false)),
            "kSh" => Some(("ক্ষ", true)),
            "ngk" => Some(("ঙ্ক", true)),
            "ngh" => Some(("ঙ্ঘ", true)),
            "chh" => Some(("ছ", true)),
            "ShT" => Some(("ষ্ট", true)),
            _ => None,
        } {
            out.push_str(bn);
            prev_was_consonant = is_cons;
            i += 3;
            continue;
        }

        // 2-char patterns
        let two = if i + 1 < chars.len() {
            format!("{}{}", chars[i], chars[i + 1])
        } else {
            String::new()
        };

        let matched_two: Option<(&str, bool)> = match two.as_str() {
            // Consonants
            "kh" => Some(("খ", true)),
            "gh" => Some(("ঘ", true)),
            "Ng" => Some(("ঙ", true)),
            "ng" => Some(("ং", false)),
            "ch" => Some(("চ", true)),
            "Ch" => Some(("ছ", true)),
            "jh" => Some(("ঝ", true)),
            "NG" => Some(("ঞ", true)),
            "Th" => Some(("ঠ", true)),
            "Dh" => Some(("ঢ", true)),
            "th" => Some(("থ", true)),
            "dh" => Some(("ধ", true)),
            "ph" => Some(("ফ", true)),
            "bh" => Some(("ভ", true)),
            "sh" => Some(("শ", true)),
            "Sh" => Some(("ষ", true)),
            "Rh" => Some(("ঢ়", true)),
            "t`" => Some(("ৎ", false)),
            // Two-char vowels
            "oi" | "OI" => Some((if prev_was_consonant { "ৈ" } else { "ঐ" }, false)),
            "ou" | "OU" => Some((if prev_was_consonant { "ৌ" } else { "ঔ" }, false)),
            "aa" => Some((if prev_was_consonant { "া" } else { "আ" }, false)),
            "ee" | "ii" => Some((if prev_was_consonant { "ী" } else { "ঈ" }, false)),
            "oo" | "uu" => Some((if prev_was_consonant { "ূ" } else { "ঊ" }, false)),
            "rr" => Some(("র", true)),
            _ => None,
        };

        if let Some((bn, is_cons)) = matched_two {
            out.push_str(bn);
            prev_was_consonant = is_cons;
            i += 2;
            continue;
        }

        // Single char
        let ch = chars[i];
        match ch {
            // Vowels
            'a' => {
                if prev_was_consonant {
                    out.push('া');
                } else {
                    out.push('আ');
                }
                prev_was_consonant = false;
            }
            'A' => {
                out.push('আ');
                prev_was_consonant = false;
            }
            'i' => {
                if prev_was_consonant {
                    out.push('ি');
                } else {
                    out.push('ই');
                }
                prev_was_consonant = false;
            }
            'I' => {
                if prev_was_consonant {
                    out.push('ী');
                } else {
                    out.push('ঈ');
                }
                prev_was_consonant = false;
            }
            'u' => {
                if prev_was_consonant {
                    out.push('ু');
                } else {
                    out.push('উ');
                }
                prev_was_consonant = false;
            }
            'U' => {
                if prev_was_consonant {
                    out.push('ূ');
                } else {
                    out.push('ঊ');
                }
                prev_was_consonant = false;
            }
            'e' => {
                if prev_was_consonant {
                    out.push('ে');
                } else {
                    out.push('এ');
                }
                prev_was_consonant = false;
            }
            'E' => {
                out.push('এ');
                prev_was_consonant = false;
            }
            'o' => {
                if prev_was_consonant {
                    // Inherent vowel 'o' drops out after consonant in Bengali script
                } else {
                    out.push('অ');
                }
                prev_was_consonant = false;
            }
            'O' => {
                if prev_was_consonant {
                    out.push('ো');
                } else {
                    out.push('ও');
                }
                prev_was_consonant = false;
            }
            // Explicit hasanta (for conjuncts like k+h or b+n: "b`n" or "b^")
            '`' | '^' => {
                out.push('্');
                prev_was_consonant = false;
            }
            ':' => {
                if prev_was_consonant {
                    out.push('ঃ');
                    prev_was_consonant = false;
                } else {
                    out.push(':');
                }
            }
            // Consonants
            'k' => {
                out.push('ক');
                prev_was_consonant = true;
            }
            'g' => {
                out.push('গ');
                prev_was_consonant = true;
            }
            'c' => {
                out.push('চ');
                prev_was_consonant = true;
            }
            'j' => {
                out.push('জ');
                prev_was_consonant = true;
            }
            'J' => {
                out.push('ঝ');
                prev_was_consonant = true;
            }
            'T' => {
                out.push('ট');
                prev_was_consonant = true;
            }
            'D' => {
                out.push('ড');
                prev_was_consonant = true;
            }
            'N' => {
                out.push('ণ');
                prev_was_consonant = true;
            }
            't' => {
                out.push('ত');
                prev_was_consonant = true;
            }
            'd' => {
                out.push('দ');
                prev_was_consonant = true;
            }
            'n' => {
                out.push('ন');
                prev_was_consonant = true;
            }
            'p' => {
                out.push('প');
                prev_was_consonant = true;
            }
            'f' => {
                out.push('ফ');
                prev_was_consonant = true;
            }
            'b' => {
                out.push('ব');
                prev_was_consonant = true;
            }
            'v' => {
                out.push('ভ');
                prev_was_consonant = true;
            }
            'm' => {
                out.push('ম');
                prev_was_consonant = true;
            }
            'z' => {
                out.push('য');
                prev_was_consonant = true;
            }
            'r' => {
                out.push('র');
                prev_was_consonant = true;
            }
            'l' => {
                out.push('ল');
                prev_was_consonant = true;
            }
            'S' => {
                out.push('শ');
                prev_was_consonant = true;
            }
            's' => {
                out.push('স');
                prev_was_consonant = true;
            }
            'h' => {
                out.push('হ');
                prev_was_consonant = true;
            }
            'R' => {
                out.push_str("ড়");
                prev_was_consonant = true;
            }
            'y' => {
                out.push_str("য়");
                prev_was_consonant = true;
            }
            'w' => {
                out.push('ও');
                prev_was_consonant = false;
            }
            'q' => {
                out.push('ক');
                prev_was_consonant = true;
            }
            'x' => {
                out.push_str("ক্স");
                prev_was_consonant = true;
            }
            '.' => {
                out.push('।');
                prev_was_consonant = false;
            }
            '0' => {
                out.push('০');
                prev_was_consonant = false;
            }
            '1' => {
                out.push('১');
                prev_was_consonant = false;
            }
            '2' => {
                out.push('২');
                prev_was_consonant = false;
            }
            '3' => {
                out.push('৩');
                prev_was_consonant = false;
            }
            '4' => {
                out.push('৪');
                prev_was_consonant = false;
            }
            '5' => {
                out.push('৫');
                prev_was_consonant = false;
            }
            '6' => {
                out.push('৬');
                prev_was_consonant = false;
            }
            '7' => {
                out.push('৭');
                prev_was_consonant = false;
            }
            '8' => {
                out.push('৮');
                prev_was_consonant = false;
            }
            '9' => {
                out.push('৯');
                prev_was_consonant = false;
            }
            other => {
                out.push(other);
                prev_was_consonant = false;
            }
        }
        i += 1;
    }

    out
}

/// Basic Japanese Romaji -> Hiragana transliterator for live typing.
/// Operates on Unicode scalar values (`char`) so non-ASCII input can never panic.
pub fn romaji_to_hiragana(input: &str) -> String {
    let chars: Vec<char> = input.chars().flat_map(|c| c.to_lowercase()).collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        // 3-char syllables (ASCII fast check)
        if i + 2 < chars.len()
            && chars[i].is_ascii_alphabetic()
            && chars[i + 1].is_ascii_alphabetic()
            && chars[i + 2].is_ascii_alphabetic()
        {
            let key = [chars[i], chars[i + 1], chars[i + 2]];
            let mapped = match key {
                ['s', 'h', 'a'] => Some("しゃ"),
                ['s', 'h', 'u'] => Some("しゅ"),
                ['s', 'h', 'o'] => Some("しょ"),
                ['c', 'h', 'i'] => Some("ち"),
                ['c', 'h', 'a'] => Some("ちゃ"),
                ['c', 'h', 'u'] => Some("ちゅ"),
                ['c', 'h', 'o'] => Some("ちょ"),
                ['t', 's', 'u'] => Some("つ"),
                ['k', 'y', 'a'] => Some("きゃ"),
                ['k', 'y', 'u'] => Some("きゅ"),
                ['k', 'y', 'o'] => Some("きょ"),
                ['n', 'y', 'a'] => Some("にゃ"),
                ['n', 'y', 'u'] => Some("にゅ"),
                ['n', 'y', 'o'] => Some("にょ"),
                ['h', 'y', 'a'] => Some("ひゃ"),
                ['h', 'y', 'u'] => Some("ひゅ"),
                ['h', 'y', 'o'] => Some("ひょ"),
                ['r', 'y', 'a'] => Some("りゃ"),
                ['r', 'y', 'u'] => Some("りゅ"),
                ['r', 'y', 'o'] => Some("りょ"),
                _ => None,
            };
            if let Some(m) = mapped {
                out.push_str(m);
                i += 3;
                continue;
            }
        }
        // 2-char syllables
        if i + 1 < chars.len()
            && chars[i].is_ascii_alphabetic()
            && chars[i + 1].is_ascii_alphabetic()
        {
            let key = [chars[i], chars[i + 1]];
            let mapped = match key {
                ['k', 'a'] => Some("か"),
                ['k', 'i'] => Some("き"),
                ['k', 'u'] => Some("く"),
                ['k', 'e'] => Some("け"),
                ['k', 'o'] => Some("こ"),
                ['s', 'a'] => Some("さ"),
                ['s', 'i'] | ['s', 'h'] => Some("し"),
                ['s', 'u'] => Some("す"),
                ['s', 'e'] => Some("せ"),
                ['s', 'o'] => Some("そ"),
                ['t', 'a'] => Some("た"),
                ['t', 'i'] => Some("ち"),
                ['t', 'u'] => Some("つ"),
                ['t', 'e'] => Some("て"),
                ['t', 'o'] => Some("と"),
                ['n', 'a'] => Some("な"),
                ['n', 'i'] => Some("に"),
                ['n', 'u'] => Some("ぬ"),
                ['n', 'e'] => Some("ね"),
                ['n', 'o'] => Some("の"),
                ['h', 'a'] => Some("は"),
                ['h', 'i'] => Some("ひ"),
                ['f', 'u'] | ['h', 'u'] => Some("ふ"),
                ['h', 'e'] => Some("へ"),
                ['h', 'o'] => Some("ほ"),
                ['m', 'a'] => Some("ま"),
                ['m', 'i'] => Some("み"),
                ['m', 'u'] => Some("む"),
                ['m', 'e'] => Some("め"),
                ['m', 'o'] => Some("も"),
                ['y', 'a'] => Some("や"),
                ['y', 'u'] => Some("ゆ"),
                ['y', 'o'] => Some("よ"),
                ['r', 'a'] => Some("ら"),
                ['r', 'i'] => Some("り"),
                ['r', 'u'] => Some("る"),
                ['r', 'e'] => Some("れ"),
                ['r', 'o'] => Some("ろ"),
                ['w', 'a'] => Some("わ"),
                ['w', 'o'] => Some("を"),
                ['g', 'a'] => Some("が"),
                ['g', 'i'] => Some("ぎ"),
                ['g', 'u'] => Some("ぐ"),
                ['g', 'e'] => Some("げ"),
                ['g', 'o'] => Some("ご"),
                ['z', 'a'] => Some("ざ"),
                ['j', 'i'] | ['z', 'i'] => Some("じ"),
                ['z', 'u'] => Some("ず"),
                ['z', 'e'] => Some("ぜ"),
                ['z', 'o'] => Some("ぞ"),
                ['d', 'a'] => Some("だ"),
                ['d', 'e'] => Some("で"),
                ['d', 'o'] => Some("ど"),
                ['b', 'a'] => Some("ば"),
                ['b', 'i'] => Some("び"),
                ['b', 'u'] => Some("ぶ"),
                ['b', 'e'] => Some("べ"),
                ['b', 'o'] => Some("ぼ"),
                ['p', 'a'] => Some("ぱ"),
                ['p', 'i'] => Some("ぴ"),
                ['p', 'u'] => Some("ぷ"),
                ['p', 'e'] => Some("ぺ"),
                ['p', 'o'] => Some("ぽ"),
                ['n', 'n'] => Some("ん"),
                _ => None,
            };
            if let Some(m) = mapped {
                out.push_str(m);
                i += 2;
                continue;
            }
        }
        // 1-char
        match chars[i] {
            'a' => out.push('あ'),
            'i' => out.push('い'),
            'u' => out.push('う'),
            'e' => out.push('え'),
            'o' => out.push('お'),
            other => out.push(other),
        }
        i += 1;
    }
    out
}

/// Expands text shortcuts / snippets if matched exactly.
pub fn expand_shortcut(word: &str, shortcuts: &HashMap<String, String>) -> Option<String> {
    shortcuts.get(word).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_avro_basic_words() {
        assert_eq!(phonetic_to_bangla("amar"), "আমার");
        assert_eq!(phonetic_to_bangla("bangla"), "বাংলা");
        assert_eq!(phonetic_to_bangla("khabo"), "খাব");
        assert_eq!(phonetic_to_bangla("12345"), "১২৩৪৫");
        assert_eq!(phonetic_to_bangla(""), "");
        assert_eq!(phonetic_to_bangla("বাংলা🎉"), "বাংলা🎉");
    }

    #[test]
    fn test_romaji_basic() {
        assert_eq!(romaji_to_hiragana("konnnichiwa"), "こんにちわ");
        assert_eq!(romaji_to_hiragana("arigatou"), "ありがとう");
        // Must never panic on non-ASCII characters (previously panicked on byte slicing)
        assert_eq!(romaji_to_hiragana("ーa"), "ーあ");
        assert_eq!(romaji_to_hiragana("বাংলাka"), "বাংলাか");
        assert_eq!(romaji_to_hiragana("🎉"), "🎉");
    }
}
