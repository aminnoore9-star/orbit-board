# 🪐 Orbit Board (Rust)

**Orbit Board** হলো **Windows, Linux এবং macOS**-এর জন্য তৈরি একটি হালকা, প্রাইভেসি-ফার্স্ট, ওপেন-সোর্স (Apache-2.0) ক্রস-প্ল্যাটফর্ম ডেস্কটপ কিবোর্ড—যা **PixelBoard** ও **Orbit Board (Android)**-এর সেরা ফিচার এবং ডিজাইনকে একত্রিত করে সম্পূর্ণ **Rust**-এ লেখা।

---

## ✨ মূল ফিচারসমূহ

### 🎨 থিম ও UI ডিজাইন
- **৫৬টি কিউরেটেড থিম · ১৬টি ফ্যামিলি:** Orbit Originals (Matte Orbit, Liquid Glass, Material 3 Expressive, AMOLED…), Pastel, **Catppuccin** (Mocha/Macchiato/Frappé/Latte), **Tokyo Night** (Night/Storm/Day), **Rosé Pine** (Main/Moon/Dawn), **Kanagawa** (Wave/Dragon/Lotus), **Nord**, **GitHub Primer**, **Dracula**, **Gruvbox**, **Everforest**, **Ayu**, **One Dark**, **Nightfox**, **Solarized** ও **Modern SaaS** (Palenight, Synthwave '84, Vesper, Poimandres, Horizon, Vercel Geist, Linear, Radix Slate)
- **ডিজাইন-টোকেন আর্কিটেকচার:** প্রতিটি থিম শুধু ৮টি বেস কালার দেয়; বর্ডার, এলিভেশন, গ্লো, ফোকাস-রিং, শ্যাডো ও সেমান্টিক কালার স্বয়ংক্রিয়ভাবে derive হয় (`src/theme/tokens.rs`) — তাই ৫৬টি থিমই একই রকম সুসংগত আচরণ করে
- **WCAG AA গেট:** প্রতিটি প্যালেটের টেক্সট কনট্রাস্ট (≥ 4.5:1) ও মিউটেড টেক্সট (≥ 3:1) `cargo test` এবং জেনারেটরে যাচাই হয় — পড়া যায় না এমন কোনো থিম শিপ হয় না
- **লাইভ প্রিভিউ গ্যালারি:** `docs/themes.html` — ৫৬টি থিমের রিয়েল কী-বোর্ড প্রিভিউ (একই টোকেন থেকে জেনারেটেড)
- **দ্বিভাষিক ইন্টারফেস:** English (`EN UI`) ও বাংলা (`বাংলা UI`) এক ক্লিকে পরিবর্তন
- **Dynamic Key Ripple অ্যানিমেশন**, কাস্টমাইজেবল **Key Height রিসাইজ স্লাইডার**, **Localized Number Row**, এবং **Quick Edit (`Sel All / Copy / Cut / Paste / Undo / Redo / Aa Case / ← →`)** টুলবার
- স্বয়ংক্রিয় OS Fallback Font লোডার (বাংলা, আরবি, দেবনাগরী, সিরিলিক, CJK ও ইমোজি)

### 🌍 মাল্টি-ল্যাঙ্গুয়েজ সাপোর্ট (২১+ বিল্ট-ইন + Custom JSON)
- **বাংলা সুইট:** Avro Phonetic (লাইভ প্রিভিউ ও যুক্তাক্ষর/কার/অঙ্ক), Probhat (Shift লেয়ারসহ), Jatiyo (National)
- **RTL ভাষা:** Arabic (`العربية`), Urdu (`اردو`), Persian (`فارسی`), Hebrew (`עברית`)
- **বিশ্বের অন্যান্য ভাষা:** English, Hindi, Russian, Spanish, French (AZERTY), German (QWERTZ), Turkish, Portuguese, Greek, Thai, Indonesian, Japanese (Romaji → Hiragana), Korean (Hangul), Chinese (Pinyin)
- **Globe Key (`🌐`):** ডুপ্লিকেট স্কিপ অপশনসহ ল্যাঙ্গুয়েজ সাইকেল
- **Custom JSON Layouts:** `layouts/` ফোল্ডারে নিজের `.json` লেআউট ফাইল যোগ করুন (`layouts/custom_example.json` দেখুন)

### 🎙 Hybrid Online/Offline Voice Typing + 🛒 Model Marketplace
- **৩টি মোড:** `Hybrid Auto`, `Offline Local`, `Online Cloud`
- **Model Marketplace:**
  - **Whisper** (`Tiny`, `Base`, `Small`, `Large-v3-Turbo Q5`)
  - **SenseVoice-Small (Alibaba FunAudioLLM)** — আল্ট্রা-ফাস্ট মাল্টি-ল্যাঙ্গুয়েজ
  - **Paraformer (Alibaba FunASR)** — রিয়েল-টাইম লো-লেটেন্সি
  - **Meta MMS-1B-All** — ১,০০০+ ভাষা (বাংলাসহ)
- ব্যাকগ্রাউন্ডে **Download** (লাইভ প্রগ্রেস ও Cancel), **Delete**, **Use Active**, এবং লোকাল `.bin` / `.onnx` / `.gguf` **Custom Import**
- **Gemini Rambler-স্টাইল ন্যাচারাল ডিক্টেশন ক্লিনার:** `"um"`, `"uh"`, `"মানে"` ফিলার রিমুভ, সেলফ-কারেকশন, ভয়েস কমান্ড (`new line`, `period`, `দাঁড়ি`), **Verbatim Dictation** টগল ও **Mute Voice Sound**

### ✨ AI Writing Assistant, Translate & Extended Clipboard
- **AI Fix:** প্রুফরিড সাজেশন চিপ, **Tone Rewrite** (`Professional`, `Casual`, `Concise`, `Emotive`), ও **Cycle Case**
- **Unlimited & Clipboard Translate:** অফলাইন স্টার্টার ডিকশনারি + কপি করা লেখা এক ক্লিকে অনুবাদ ও ইনসার্ট
- **Clipboard History (100 clips):** সিস্টেম ক্লিপবোর্ড পোলিং, Pin/Unpin, সার্চ, Retention Policy (`1h / 24h / 7d / 30d / Never`), Clear Unpinned / Clear All
- **Text Shortcuts / Snippets:** যেমন `/hi` → `আসসালামু আলাইকুম!`
- **Local Backup & Restore:** সব সেটিংস, পিন করা ক্লিপ ও শর্টকাট লোকালে JSON এক্সপোর্ট ও রিস্টোর

---

## 🚀 বিল্ড ও রান

```bash
# ইউনিট টেস্ট
cargo test

# ডেভ রান
cargo run

# অপ্টিমাইজড রিলিজ বিল্ড
cargo build --release
```

### Linux ডিপেনডেন্সি (Ubuntu/Debian)
```bash
sudo apt-get install -y libx11-dev libxcb1-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev pkg-config
```

## 📂 প্রজেক্ট স্ট্রাকচার
```text
orbit-board/
├── Cargo.toml
├── .github/workflows/build.yml   # Windows build + theme token gates
├── layouts/custom_example.json   # কাস্টম JSON লেআউট উদাহরণ
├── tools/themes.json             # ৫৬ থিমের একক সোর্স (প্যালেট + attribution)
├── tools/build_themes.py         # জেনারেটর + WCAG কনট্রাস্ট গেট
├── docs/themes.html              # ৫৬ থিমের লাইভ প্রিভিউ গ্যালারি
└── src/
    ├── main.rs          # অ্যাপ এন্ট্রি ও ফন্ট লোডার
    ├── app.rs           # মূল UI (সকল ট্যাব ও থিম)
    ├── theme/
    │   ├── mod.rs       # ThemeKind (56), ThemeFamily (16), apply_theme()
    │   ├── tokens.rs    # Spec → Palette ডিজাইন-টোকেন derivation + WCAG helpers
    │   └── palettes.rs  # জেনারেটেড প্যালেট টেবিল (হাতে এডিট করবেন না)
    ├── i18n.rs          # English / বাংলা UI হেল্পার
    ├── layouts.rs       # ২১+ ভাষা ও Shift/Symbols লেয়ার
    ├── translit.rs      # Avro বাংলা ও Japanese Romaji ইঞ্জিন
    ├── clipboard.rs     # ১০০-ক্লিপ হিস্ট্রি ও Retention
    ├── ai_tools.rs      # Rambler ক্লিনার, AI Tone, Translate, Undo
    ├── emoji.rs         # সার্চেবল ইমোজি ক্যাটালগ
    ├── voice.rs         # Hybrid Voice ইঞ্জিন
    ├── marketplace.rs   # ASR মডেল মার্কেটপ্লেস (ডাউনলোড/ডিলিট)
    ├── config.rs        # Local Backup & Restore
    └── typer.rs         # ক্রস-প্ল্যাটফর্ম enigo কী-ইনজেক্টর
```

## 🎨 থিম কনট্রিবিউট করা

সব থিমের একক সোর্স: `tools/themes.json`। নতুন থিম যোগ করতে —

```bash
# ১. tools/themes.json-এ একটি entry যোগ করুন (id, label, family, ৮টি hex, rounding, source)
# ২. রিজেনারেট + ভ্যালিডেট (কনট্রাস্ট গেট ফেল করলে আউটপুট দেবে না)
python3 tools/build_themes.py
# ৩. ফলাফল যাচাই
python3 tools/build_themes.py --check   # জেনারেটেড ফাইল আপ-টু-ডেট কিনা
cargo test theme::                       # WCAG + serde back-compat টেস্ট
```

### CI-তে থিম গেট (ঐচ্ছিক)
`.github/workflows/build.yml`-এ এই জবটি যোগ করলে প্রতিটি PR-এ ড্রিফট ও কনট্রাস্ট ফেল
ধরা পড়বে (ওয়ার্কফ্লো ফাইল এডিট করতে GitHub `workflows` পারমিশন লাগে):

```yaml
  theme-tokens:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with: { python-version: "3.12" }
      - run: python3 tools/build_themes.py --check
```

`tools/build_themes.py` একই সাথে `src/theme/palettes.rs` ও `docs/themes.html` তৈরি করে,
তাই ব্রাউজার প্রিভিউ এবং ডেস্কটপ অ্যাপের রঙ কখনো আলাদা হতে পারে না।

## লাইসেন্স
Apache-2.0
