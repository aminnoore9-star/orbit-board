use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum UiLang {
    #[default]
    English,
    Bangla,
}

impl UiLang {
    pub fn toggle(self) -> Self {
        match self {
            UiLang::English => UiLang::Bangla,
            UiLang::Bangla => UiLang::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            UiLang::English => "EN UI",
            UiLang::Bangla => "বাংলা UI",
        }
    }

    pub fn s<'a>(self, en: &'a str, bn: &'a str) -> &'a str {
        match self {
            UiLang::English => en,
            UiLang::Bangla => bn,
        }
    }
}
