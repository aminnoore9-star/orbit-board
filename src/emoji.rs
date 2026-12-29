pub struct EmojiCategory {
    pub name: &'static str,
    pub items: &'static [(&'static str, &'static str)], // (emoji, search keywords)
}

pub fn categories() -> &'static [EmojiCategory] {
    &[
        EmojiCategory {
            name: "Smileys",
            items: &[
                ("😀", "smile happy grin"),
                ("😁", "grin happy joy"),
                ("😂", "laugh cry lol"),
                ("🤣", "rofl laugh"),
                ("😊", "blush warm smile"),
                ("😍", "love heart eyes"),
                ("🥰", "love hearts"),
                ("😘", "kiss love"),
                ("😎", "cool sunglasses"),
                ("🤔", "think hmm"),
                ("🤗", "hug"),
                ("🥳", "party celebrate"),
                ("😭", "cry sad"),
                ("😴", "sleep tired"),
                ("🤯", "mind blown wow"),
                ("🙏", "pray thanks please"),
            ],
        },
        EmojiCategory {
            name: "Hands",
            items: &[
                ("👍", "thumbs up ok yes"),
                ("👎", "thumbs down no"),
                ("👏", "clap applause"),
                ("🙌", "hooray praise"),
                ("🤝", "handshake deal"),
                ("✌️", "peace victory"),
                ("👌", "ok nice"),
                ("💪", "strong power"),
                ("👋", "wave hello bye"),
                ("🫶", "heart hands love"),
                ("☝️", "point up one"),
                ("✍️", "write pen"),
            ],
        },
        EmojiCategory {
            name: "Orbit & Tech",
            items: &[
                ("🪐", "orbit planet saturn"),
                ("🚀", "rocket launch fast"),
                ("✨", "sparkle ai magic"),
                ("🎤", "mic voice speak"),
                ("⌨️", "keyboard type"),
                ("💻", "laptop computer"),
                ("📱", "phone mobile"),
                ("🔒", "lock privacy safe"),
                ("🌍", "globe world language"),
                ("🌐", "internet web translate"),
                ("⚡", "fast lightning power"),
                ("🔥", "fire hot awesome"),
                ("💡", "idea light"),
                ("🎯", "target goal"),
                ("⭐", "star favorite"),
                ("❤️", "red heart love"),
            ],
        },
        EmojiCategory {
            name: "Flags & Symbols",
            items: &[
                ("🇧🇩", "bangladesh bangla bd"),
                ("🇺🇸", "usa english us"),
                ("🇬🇧", "uk english"),
                ("🇸🇦", "saudi arabic"),
                ("🇮🇳", "india hindi"),
                ("🇵🇰", "pakistan urdu"),
                ("🇯🇵", "japan japanese"),
                ("🇰🇷", "korea korean"),
                ("🇨🇳", "china chinese"),
                ("🇹🇷", "turkey turkish"),
                ("🇩🇪", "germany german"),
                ("🇫🇷", "france french"),
                ("🇪🇸", "spain spanish"),
                ("✅", "check done ok"),
                ("❌", "cross cancel no"),
                ("⚠️", "warning alert"),
            ],
        },
    ]
}

pub fn search(query: &str) -> Vec<&'static str> {
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    for cat in categories() {
        for (emoji, keywords) in cat.items {
            if q.is_empty() || keywords.contains(&q) || *emoji == q {
                out.push(*emoji);
            }
        }
    }
    out
}
