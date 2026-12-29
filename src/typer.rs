use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Cross-platform text & key injector for Windows, Linux (X11/Wayland), and macOS.
/// Gracefully handles headless environments where no display server is attached.
pub struct Typer {
    enigo: Option<Enigo>,
    pub draft_mirror: String,
    pub available: bool,
}

const MAX_DRAFT_MIRROR_BYTES: usize = 16 * 1024;

impl Typer {
    pub fn new() -> Self {
        let enigo = Enigo::new(&Settings::default()).ok();
        let available = enigo.is_some();
        Self {
            enigo,
            draft_mirror: String::new(),
            available,
        }
    }

    fn trim_draft_mirror(&mut self) {
        if self.draft_mirror.len() > MAX_DRAFT_MIRROR_BYTES {
            let cut = self.draft_mirror.len() - MAX_DRAFT_MIRROR_BYTES / 2;
            let safe = self
                .draft_mirror
                .char_indices()
                .map(|(i, _)| i)
                .find(|&i| i >= cut)
                .unwrap_or(self.draft_mirror.len());
            self.draft_mirror.drain(..safe);
        }
    }

    /// Sends a Unicode string (English, Bangla, Arabic, CJK, Emoji, etc.) to the active window.
    pub fn type_text(&mut self, text: &str) {
        self.draft_mirror.push_str(text);
        self.trim_draft_mirror();
        if let Some(enigo) = self.enigo.as_mut() {
            let _ = enigo.text(text);
        }
    }

    /// Sends a backspace key event.
    pub fn backspace(&mut self) {
        self.draft_mirror.pop();
        if let Some(enigo) = self.enigo.as_mut() {
            let _ = enigo.key(Key::Backspace, Direction::Click);
        }
    }

    /// Sends an Enter/Return key event.
    pub fn enter(&mut self) {
        self.draft_mirror.push('\n');
        self.trim_draft_mirror();
        if let Some(enigo) = self.enigo.as_mut() {
            let _ = enigo.key(Key::Return, Direction::Click);
        }
    }

    #[allow(dead_code)]
    pub fn tab(&mut self) {
        self.draft_mirror.push('\t');
        if let Some(enigo) = self.enigo.as_mut() {
            let _ = enigo.key(Key::Tab, Direction::Click);
        }
    }

    pub fn arrow_left(&mut self) {
        if let Some(enigo) = self.enigo.as_mut() {
            let _ = enigo.key(Key::LeftArrow, Direction::Click);
        }
    }

    pub fn arrow_right(&mut self) {
        if let Some(enigo) = self.enigo.as_mut() {
            let _ = enigo.key(Key::RightArrow, Direction::Click);
        }
    }

    pub fn select_all(&mut self) {
        self.send_shortcut('a');
    }

    pub fn copy(&mut self) {
        self.send_shortcut('c');
    }

    pub fn cut(&mut self) {
        self.send_shortcut('x');
    }

    pub fn paste(&mut self) {
        self.send_shortcut('v');
    }

    pub fn undo(&mut self) {
        self.send_shortcut('z');
    }

    pub fn redo(&mut self) {
        self.send_shortcut('y');
    }

    fn send_shortcut(&mut self, ch: char) {
        if let Some(enigo) = self.enigo.as_mut() {
            #[cfg(target_os = "macos")]
            let modifier = Key::Meta;
            #[cfg(not(target_os = "macos"))]
            let modifier = Key::Control;

            let _ = enigo.key(modifier, Direction::Press);
            let _ = enigo.key(Key::Unicode(ch), Direction::Click);
            let _ = enigo.key(modifier, Direction::Release);
        }
    }
}
