//! IME composition state and UTF-8 safe single-line/multi-line text editing model.

use crate::Clipboard;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImeEvent {
    Enabled,
    Preedit {
        text: String,
        cursor: Option<(usize, usize)>,
    },
    Commit(String),
    Disabled,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImeState {
    pub enabled: bool,
    pub preedit: String,
    pub cursor: Option<(usize, usize)>,
}

impl ImeState {
    pub fn is_composing(&self) -> bool {
        !self.preedit.is_empty()
    }

    /// Applies an IME event and returns committed text if the composition finished.
    pub fn apply(&mut self, event: ImeEvent) -> Option<String> {
        match event {
            ImeEvent::Enabled => {
                self.enabled = true;
                None
            }
            ImeEvent::Preedit { text, cursor } => {
                self.enabled = true;
                self.preedit = text;
                self.cursor = cursor;
                None
            }
            ImeEvent::Commit(committed) => {
                self.preedit.clear();
                self.cursor = None;
                Some(committed)
            }
            ImeEvent::Disabled => {
                self.enabled = false;
                self.preedit.clear();
                self.cursor = None;
                None
            }
        }
    }
}

/// Pure, UTF-8 char-boundary safe text buffer with selection, IME, and clipboard helpers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextInputState {
    text: String,
    /// Anchor byte offset (start of selection).
    anchor: usize,
    /// Active caret byte offset.
    caret: usize,
    pub ime: ImeState,
}

impl TextInputState {
    pub fn new(initial: impl Into<String>) -> Self {
        let text = initial.into();
        let len = text.len();
        Self {
            text,
            anchor: len,
            caret: len,
            ime: ImeState::default(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    pub fn selection_range(&self) -> (usize, usize) {
        if self.anchor <= self.caret {
            (self.anchor, self.caret)
        } else {
            (self.caret, self.anchor)
        }
    }

    pub fn selected_text(&self) -> &str {
        let (start, end) = self.selection_range();
        &self.text[start..end]
    }

    pub fn has_selection(&self) -> bool {
        self.anchor != self.caret
    }

    /// Returns display text with active IME preedit spliced at the caret.
    pub fn display_text(&self) -> String {
        if !self.ime.is_composing() {
            return self.text.clone();
        }
        let (start, end) = self.selection_range();
        let mut out = String::with_capacity(self.text.len() + self.ime.preedit.len());
        out.push_str(&self.text[..start]);
        out.push_str(&self.ime.preedit);
        out.push_str(&self.text[end..]);
        out
    }

    pub fn set_text(&mut self, value: impl Into<String>) {
        self.text = value.into();
        let len = self.text.len();
        self.anchor = len;
        self.caret = len;
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.text.len();
    }

    pub fn collapse_to_caret(&mut self) {
        self.anchor = self.caret;
    }

    pub fn delete_selection(&mut self) -> bool {
        if !self.has_selection() {
            return false;
        }
        let (start, end) = self.selection_range();
        self.text.replace_range(start..end, "");
        self.anchor = start;
        self.caret = start;
        true
    }

    pub fn insert_str(&mut self, s: &str) {
        self.delete_selection();
        self.text.insert_str(self.caret, s);
        self.caret += s.len();
        self.anchor = self.caret;
    }

    pub fn backspace(&mut self) {
        if self.delete_selection() || self.caret == 0 {
            return;
        }
        let prev = prev_char_boundary(&self.text, self.caret);
        self.text.replace_range(prev..self.caret, "");
        self.caret = prev;
        self.anchor = prev;
    }

    pub fn delete_forward(&mut self) {
        if self.delete_selection() || self.caret >= self.text.len() {
            return;
        }
        let next = next_char_boundary(&self.text, self.caret);
        self.text.replace_range(self.caret..next, "");
        self.anchor = self.caret;
    }

    pub fn move_left(&mut self, extend_selection: bool) {
        if !extend_selection && self.has_selection() {
            let (start, _) = self.selection_range();
            self.caret = start;
            self.anchor = start;
            return;
        }
        self.caret = prev_char_boundary(&self.text, self.caret);
        if !extend_selection {
            self.anchor = self.caret;
        }
    }

    pub fn move_right(&mut self, extend_selection: bool) {
        if !extend_selection && self.has_selection() {
            let (_, end) = self.selection_range();
            self.caret = end;
            self.anchor = end;
            return;
        }
        self.caret = next_char_boundary(&self.text, self.caret);
        if !extend_selection {
            self.anchor = self.caret;
        }
    }

    pub fn move_home(&mut self, extend_selection: bool) {
        self.caret = 0;
        if !extend_selection {
            self.anchor = 0;
        }
    }

    pub fn move_end(&mut self, extend_selection: bool) {
        self.caret = self.text.len();
        if !extend_selection {
            self.anchor = self.caret;
        }
    }

    pub fn apply_ime(&mut self, event: ImeEvent) {
        if let Some(committed) = self.ime.apply(event) {
            self.insert_str(&committed);
        }
    }

    pub fn copy_to(&self, clipboard: &mut dyn Clipboard) -> bool {
        if !self.has_selection() {
            return false;
        }
        clipboard.set_text(self.selected_text()).is_ok()
    }

    pub fn cut_to(&mut self, clipboard: &mut dyn Clipboard) -> bool {
        if !self.copy_to(clipboard) {
            return false;
        }
        self.delete_selection()
    }

    pub fn paste_from(&mut self, clipboard: &mut dyn Clipboard) -> bool {
        let Ok(text) = clipboard.get_text() else {
            return false;
        };
        if text.is_empty() {
            return false;
        }
        self.insert_str(&text);
        true
    }
}

fn prev_char_boundary(s: &str, idx: usize) -> usize {
    if idx == 0 {
        return 0;
    }
    let mut i = idx.min(s.len()) - 1;
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn next_char_boundary(s: &str, idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    let mut i = idx + 1;
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}
