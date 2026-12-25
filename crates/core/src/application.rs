use crate::{ImeEvent, Scene};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl Modifiers {
    /// Returns true when the platform command modifier (Ctrl or Meta) is held.
    pub const fn command(self) -> bool {
        self.ctrl || self.meta
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Move(f32, f32),
    Down,
    Up,
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    Scroll(i32),
    ScrollDelta(f32, f32),
    ModifiersChanged(Modifiers),
    Key(String),
    KeyUp(String),
    KeyPress {
        key: String,
        text: Option<String>,
        modifiers: Modifiers,
    },
    Ime(ImeEvent),
    Resize(i32, i32),
    SystemThemeChanged(bool),
    FileDropped(std::path::PathBuf),
}

pub trait Application: 'static {
    fn scene(&self) -> Scene;
    fn update(&mut self, event: Event);
}
