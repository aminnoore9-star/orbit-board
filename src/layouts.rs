use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum LayerMode {
    #[default]
    Letters,
    Symbols,
    MoreSymbols,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CustomLayout {
    pub id: String,
    pub name: String,
    pub short_label: String,
    pub rtl: bool,
    pub rows: Vec<Vec<String>>,
    #[serde(default)]
    pub shift_rows: Vec<Vec<String>>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize, Hash)]
pub enum Language {
    English,
    BanglaAvro,
    BanglaProbhat,
    BanglaJatiyo,
    Arabic,
    Urdu,
    Hindi,
    Persian,
    Hebrew,
    Russian,
    Spanish,
    French,
    German,
    Turkish,
    Portuguese,
    Greek,
    Thai,
    Indonesian,
    JapaneseRomaji,
    Korean,
    ChinesePinyin,
    Custom(String),
}

impl Language {
    pub fn built_in() -> Vec<Language> {
        vec![
            Language::English,
            Language::BanglaAvro,
            Language::BanglaProbhat,
            Language::BanglaJatiyo,
            Language::Arabic,
            Language::Urdu,
            Language::Hindi,
            Language::Persian,
            Language::Hebrew,
            Language::Russian,
            Language::Spanish,
            Language::French,
            Language::German,
            Language::Turkish,
            Language::Portuguese,
            Language::Greek,
            Language::Thai,
            Language::Indonesian,
            Language::JapaneseRomaji,
            Language::Korean,
            Language::ChinesePinyin,
        ]
    }

    pub fn label(&self) -> String {
        match self {
            Language::English => "EN".into(),
            Language::BanglaAvro => "বাং (অভ্র)".into(),
            Language::BanglaProbhat => "বাং (প্রভাত)".into(),
            Language::BanglaJatiyo => "বাং (জাতীয়)".into(),
            Language::Arabic => "العربية".into(),
            Language::Urdu => "اردو".into(),
            Language::Hindi => "हिन्दी".into(),
            Language::Persian => "فارسی".into(),
            Language::Hebrew => "עברית".into(),
            Language::Russian => "Русский".into(),
            Language::Spanish => "ES".into(),
            Language::French => "FR".into(),
            Language::German => "DE".into(),
            Language::Turkish => "TR".into(),
            Language::Portuguese => "PT".into(),
            Language::Greek => "Ελ".into(),
            Language::Thai => "ไทย".into(),
            Language::Indonesian => "ID".into(),
            Language::JapaneseRomaji => "日本語".into(),
            Language::Korean => "한국어".into(),
            Language::ChinesePinyin => "中文".into(),
            Language::Custom(id) => id.clone(),
        }
    }

    pub fn full_name(&self) -> String {
        match self {
            Language::English => "English (US)".into(),
            Language::BanglaAvro => "বাংলা — Avro Phonetic".into(),
            Language::BanglaProbhat => "বাংলা — Probhat".into(),
            Language::BanglaJatiyo => "বাংলা — Jatiyo (National)".into(),
            Language::Arabic => "Arabic (العربية · RTL)".into(),
            Language::Urdu => "Urdu (اردو · RTL)".into(),
            Language::Hindi => "Hindi (हिन्दी · Devanagari)".into(),
            Language::Persian => "Persian (فارسی · RTL)".into(),
            Language::Hebrew => "Hebrew (עברית · RTL)".into(),
            Language::Russian => "Russian (Русский)".into(),
            Language::Spanish => "Spanish (Español)".into(),
            Language::French => "French (Français AZERTY)".into(),
            Language::German => "German (Deutsch QWERTZ)".into(),
            Language::Turkish => "Turkish (Türkçe)".into(),
            Language::Portuguese => "Portuguese (Português)".into(),
            Language::Greek => "Greek (Ελληνικά)".into(),
            Language::Thai => "Thai (ไทย)".into(),
            Language::Indonesian => "Indonesian (Bahasa)".into(),
            Language::JapaneseRomaji => "Japanese (Romaji → Hiragana)".into(),
            Language::Korean => "Korean (한국어 Hangul)".into(),
            Language::ChinesePinyin => "Chinese (中文 Pinyin)".into(),
            Language::Custom(id) => format!("Custom: {id}"),
        }
    }

    pub fn bcp47(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::BanglaAvro | Language::BanglaProbhat | Language::BanglaJatiyo => "bn",
            Language::Arabic => "ar",
            Language::Urdu => "ur",
            Language::Hindi => "hi",
            Language::Persian => "fa",
            Language::Hebrew => "he",
            Language::Russian => "ru",
            Language::Spanish => "es",
            Language::French => "fr",
            Language::German => "de",
            Language::Turkish => "tr",
            Language::Portuguese => "pt",
            Language::Greek => "el",
            Language::Thai => "th",
            Language::Indonesian => "id",
            Language::JapaneseRomaji => "ja",
            Language::Korean => "ko",
            Language::ChinesePinyin => "zh",
            Language::Custom(_) => "auto",
        }
    }

    pub fn is_rtl(&self, custom: &[CustomLayout]) -> bool {
        match self {
            Language::Arabic | Language::Urdu | Language::Persian | Language::Hebrew => true,
            Language::Custom(id) => custom.iter().find(|c| &c.id == id).map(|c| c.rtl).unwrap_or(false),
            _ => false,
        }
    }

    pub fn uses_translit(&self) -> bool {
        matches!(self, Language::BanglaAvro | Language::JapaneseRomaji)
    }
}

pub fn load_custom_layouts(dir: &Path) -> Vec<CustomLayout> {
    let mut layouts = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok(layout) = serde_json::from_str::<CustomLayout>(&raw) {
                        layouts.push(layout);
                    }
                }
            }
        }
    }
    layouts
}

pub fn number_row_for(lang: &Language) -> Vec<String> {
    match lang {
        Language::BanglaAvro | Language::BanglaProbhat | Language::BanglaJatiyo => {
            vec!["১", "২", "৩", "৪", "৫", "৬", "৭", "৮", "৯", "০"]
        }
        Language::Arabic | Language::Persian => {
            vec!["١", "٢", "٣", "٤", "٥", "٦", "٧", "٨", "٩", "٠"]
        }
        _ => vec!["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
    }
    .into_iter()
    .map(String::from)
    .collect()
}

pub fn rows_for(
    lang: &Language,
    layer: LayerMode,
    shift: bool,
    custom: &[CustomLayout],
) -> Vec<Vec<String>> {
    match layer {
        LayerMode::Symbols => {
            return vec![
                vec!["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
                vec!["@", "#", "$", "%", "&", "-", "+", "(", ")", "/"],
                vec!["*", "\"", "'", ":", ";", "!", "?", "।", ","],
            ]
            .into_iter()
            .map(|r| r.into_iter().map(String::from).collect())
            .collect();
        }
        LayerMode::MoreSymbols => {
            return vec![
                vec!["~", "`", "|", "•", "√", "π", "÷", "×", "¶", "△"],
                vec!["£", "¢", "€", "¥", "৳", "₹", "^", "°", "=", "{"],
                vec!["}", "\\", "©", "®", "™", "✓", "[", "]", "<", ">"],
            ]
            .into_iter()
            .map(|r| r.into_iter().map(String::from).collect())
            .collect();
        }
        LayerMode::Letters => {}
    }

    if let Language::Custom(id) = lang {
        if let Some(c) = custom.iter().find(|l| &l.id == id) {
            if shift && !c.shift_rows.is_empty() {
                return c.shift_rows.clone();
            }
            return c.rows.clone();
        }
    }

    let base: Vec<Vec<&str>> = match (lang, shift) {
        (Language::English | Language::Indonesian | Language::ChinesePinyin, false) => vec![
            vec!["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l"],
            vec!["z", "x", "c", "v", "b", "n", "m"],
        ],
        (Language::English | Language::Indonesian | Language::ChinesePinyin, true) => vec![
            vec!["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L"],
            vec!["Z", "X", "C", "V", "B", "N", "M"],
        ],
        (Language::BanglaAvro, false) => vec![
            vec!["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l"],
            vec!["z", "x", "c", "v", "b", "n", "m"],
        ],
        (Language::BanglaAvro, true) => vec![
            vec!["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L"],
            vec!["Z", "X", "C", "V", "B", "N", "M"],
        ],
        (Language::BanglaProbhat, false) => vec![
            vec!["দ", "ূ", "ী", "র", "ট", "এ", "ু", "ি", "ও", "প"],
            vec!["া", "স", "ড", "ত", "গ", "হ", "জ", "ক", "ল"],
            vec!["য", "শ", "চ", "আ", "ব", "ন", "ম", "।"],
        ],
        (Language::BanglaProbhat, true) => vec![
            vec!["ধ", "ঊ", "ঈ", "ড়", "ঠ", "ঐ", "উ", "ই", "ঔ", "ফ"],
            vec!["অ", "ষ", "ঢ", "থ", "ঘ", "ঃ", "ঝ", "খ", "ং"],
            vec!["য়", "ঙ", "ছ", "ঋ", "ভ", "ণ", "ঞ", "্"],
        ],
        (Language::BanglaJatiyo, false) => vec![
            vec!["ঙ", "য", "ড", "প", "ট", "চ", "জ", "হ", "গ", "ড়"],
            vec!["ৃ", "ু", "ি", "া", "্", "ব", "ক", "ত", "দ"],
            vec!["ং", "ম", "ন", "ল", "স", "শ", "র", "।"],
        ],
        (Language::BanglaJatiyo, true) => vec![
            vec!["ঁ", "য়", "ঢ", "ফ", "ঠ", "ছ", "ঝ", "ঞ", "ঘ", "ঢ়"],
            vec!["ৈ", "ূ", "ী", "অ", "ে", "ভ", "খ", "থ", "ধ"],
            vec!["ঃ", "ণ", "ঐ", "ৌ", "ষ", "ও", "উ", "ই"],
        ],
        (Language::Arabic, false) => vec![
            vec!["ض", "ص", "ث", "ق", "ف", "غ", "ع", "ه", "خ", "ح"],
            vec!["ش", "س", "ي", "ب", "ل", "ا", "ت", "ن", "م", "ك"],
            vec!["ئ", "ء", "ؤ", "ر", "لا", "ى", "ة", "و", "ز", "ظ"],
        ],
        (Language::Arabic, true) => vec![
            vec!["َ", "ً", "ُ", "ٌ", "لإ", "إ", "‘", "÷", "×", "؛"],
            vec!["ِ", "ٍ", "]", "[", "لأ", "أ", "ـ", "،", "/", ":"],
            vec!["~", "ْ", "}", "{", "لآ", "آ", "'", ",", ".", "؟"],
        ],
        (Language::Urdu, _) => vec![
            vec!["ق", "و", "ع", "ر", "ت", "ے", "ء", "ی", "ہ", "پ"],
            vec!["ا", "س", "د", "ف", "گ", "ح", "ج", "ک", "ل"],
            vec!["ز", "ش", "چ", "ط", "ب", "ن", "م", "۔"],
        ],
        (Language::Persian, _) => vec![
            vec!["ض", "ص", "ث", "ق", "ف", "غ", "ع", "ه", "خ", "ح"],
            vec!["ش", "س", "ی", "ب", "ل", "ا", "ت", "ن", "م", "ک"],
            vec!["ظ", "ط", "ز", "ر", "ذ", "د", "پ", "و", "گ", "چ"],
        ],
        (Language::Hebrew, _) => vec![
            vec!["/", "'", "ק", "ר", "א", "ט", "ו", "ן", "ם", "פ"],
            vec!["ש", "ד", "ג", "כ", "ע", "י", "ח", "ל", "ך", "ף"],
            vec!["ז", "ס", "ב", "ה", "נ", "מ", "צ", "ת", "ץ"],
        ],
        (Language::Hindi, false) => vec![
            vec!["क", "ख", "ग", "घ", "च", "छ", "ज", "झ", "ट", "ठ"],
            vec!["त", "थ", "द", "ध", "न", "प", "फ", "ब", "भ", "म"],
            vec!["य", "र", "ल", "व", "श", "ष", "स", "ह", "ा", "ि"],
        ],
        (Language::Hindi, true) => vec![
            vec!["अ", "आ", "इ", "ई", "उ", "ऊ", "ए", "ऐ", "ओ", "औ"],
            vec!["ी", "ु", "ू", "ृ", "े", "ै", "ो", "ौ", "्", "ं"],
            vec!["ड", "ढ", "ण", "ञ", "ङ", "ः", "ँ", "।", "ळ", "ज्ञ"],
        ],
        (Language::Russian, false) => vec![
            vec!["й", "ц", "у", "к", "е", "н", "г", "ш", "щ", "з"],
            vec!["ф", "ы", "в", "а", "п", "р", "о", "л", "д", "ж"],
            vec!["я", "ч", "с", "м", "и", "т", "ь", "б", "ю", "х"],
        ],
        (Language::Russian, true) => vec![
            vec!["Й", "Ц", "У", "К", "Е", "Н", "Г", "Ш", "Щ", "З"],
            vec!["Ф", "Ы", "В", "А", "П", "Р", "О", "Л", "Д", "Ж"],
            vec!["Я", "Ч", "С", "М", "И", "Т", "Ь", "Б", "Ю", "Х"],
        ],
        (Language::Spanish, false) => vec![
            vec!["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l", "ñ"],
            vec!["z", "x", "c", "v", "b", "n", "m", "¿", "¡"],
        ],
        (Language::Spanish, true) => vec![
            vec!["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L", "Ñ"],
            vec!["Z", "X", "C", "V", "B", "N", "M", "á", "é"],
        ],
        (Language::French, false) => vec![
            vec!["a", "z", "e", "r", "t", "y", "u", "i", "o", "p"],
            vec!["q", "s", "d", "f", "g", "h", "j", "k", "l", "m"],
            vec!["w", "x", "c", "v", "b", "n", "é", "è", "ç"],
        ],
        (Language::French, true) => vec![
            vec!["A", "Z", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["Q", "S", "D", "F", "G", "H", "J", "K", "L", "M"],
            vec!["W", "X", "C", "V", "B", "N", "à", "ù", "ê"],
        ],
        (Language::German, false) => vec![
            vec!["q", "w", "e", "r", "t", "z", "u", "i", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l", "ö"],
            vec!["y", "x", "c", "v", "b", "n", "m", "ä", "ü", "ß"],
        ],
        (Language::German, true) => vec![
            vec!["Q", "W", "E", "R", "T", "Z", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L", "Ö"],
            vec!["Y", "X", "C", "V", "B", "N", "M", "Ä", "Ü", "ẞ"],
        ],
        (Language::Turkish, false) => vec![
            vec!["q", "w", "e", "r", "t", "y", "u", "ı", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l", "ş"],
            vec!["z", "x", "c", "v", "b", "n", "m", "ğ", "ü", "ç"],
        ],
        (Language::Turkish, true) => vec![
            vec!["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L", "Ş"],
            vec!["Z", "X", "C", "V", "B", "N", "M", "Ğ", "Ü", "Ç"],
        ],
        (Language::Portuguese, false) => vec![
            vec!["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l", "ç"],
            vec!["z", "x", "c", "v", "b", "n", "m", "ã", "õ"],
        ],
        (Language::Portuguese, true) => vec![
            vec!["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L", "Ç"],
            vec!["Z", "X", "C", "V", "B", "N", "M", "Ã", "Õ"],
        ],
        (Language::Greek, false) => vec![
            vec![";", "ς", "ε", "ρ", "τ", "υ", "θ", "ι", "ο", "π"],
            vec!["α", "σ", "δ", "φ", "γ", "η", "ξ", "κ", "λ"],
            vec!["ζ", "χ", "ψ", "ω", "β", "ν", "μ"],
        ],
        (Language::Greek, true) => vec![
            vec![":", "Σ", "Ε", "Ρ", "Τ", "Υ", "Θ", "Ι", "Ο", "Π"],
            vec!["Α", "Σ", "Δ", "Φ", "Γ", "Η", "Ξ", "Κ", "Λ"],
            vec!["Ζ", "Χ", "Ψ", "Ω", "Β", "Ν", "Μ"],
        ],
        (Language::Thai, _) => vec![
            vec!["ๆ", "ไ", "ำ", "พ", "ะ", "ั", "ี", "ร", "น", "ย"],
            vec!["ฟ", "ห", "ก", "ด", "เ", "้", "่", "า", "ส", "ว"],
            vec!["ผ", "ป", "แ", "อ", "ิ", "ื", "ท", "ม", "ใ", "ฝ"],
        ],
        (Language::JapaneseRomaji, _) => vec![
            vec!["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            vec!["a", "s", "d", "f", "g", "h", "j", "k", "l"],
            vec!["z", "x", "c", "v", "b", "n", "m", "ー"],
        ],
        (Language::Korean, _) => vec![
            vec!["ㅂ", "ㅈ", "ㄷ", "ㄱ", "ㅅ", "ㅛ", "ㅕ", "ㅑ", "ㅐ", "ㅔ"],
            vec!["ㅁ", "ㄴ", "ㅇ", "ㄹ", "ㅎ", "ㅗ", "ㅓ", "ㅏ", "ㅣ"],
            vec!["ㅋ", "ㅌ", "ㅊ", "ㅍ", "ㅠ", "ㅜ", "ㅡ"],
        ],
        (Language::Custom(_), _) => unreachable!(),
    };

    base.into_iter()
        .map(|r| r.into_iter().map(String::from).collect())
        .collect()
}
