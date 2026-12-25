//! All layout inputs are counts of whole grid units. Only painters can use the inner inset.
use crate::{PALETTE, Role};

pub const UNIT: i32 = 8;
pub(crate) const INSET: i32 = UNIT / 2;
pub const GUIDE_OPACITY: f32 = 0.16;
pub const HAIRLINE: i32 = 1;
pub const RING: i32 = 2;
pub const DESKTOP: i32 = 1440;
pub const TABLET: i32 = 1024;
pub const PHONE: i32 = 375;
pub const COMPACT: i32 = 768;
pub const ICON_GRID: i32 = 24;
pub const ICON_STROKE: i32 = 2;
pub const ICON_SIZES: [i32; 5] = [12, 16, 20, 24, 32];
pub const SANS: &str = "Open Sans";
pub const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/OpenSans-Regular.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/OpenSans-Semibold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Skin {
    #[default]
    Default,
    Sky,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Theme {
    pub skin: Skin,
    pub mode: Mode,
}
impl Theme {
    pub const ALL: [Self; 4] = [
        Self::new(Skin::Default, Mode::Light),
        Self::new(Skin::Default, Mode::Dark),
        Self::new(Skin::Sky, Mode::Light),
        Self::new(Skin::Sky, Mode::Dark),
    ];
    pub const fn new(skin: Skin, mode: Mode) -> Self {
        Self { skin, mode }
    }
    pub fn index(self) -> usize {
        (self.skin == Skin::Sky) as usize * 2 + (self.mode == Mode::Dark) as usize
    }
    pub fn name(self) -> &'static str {
        ["default-light", "default-dark", "sky-light", "sky-dark"][self.index()]
    }
    pub fn color(self, role: Role) -> u32 {
        PALETTE[role as usize][self.index()]
    }
    pub fn toggle_mode(&mut self) {
        self.mode = if self.mode == Mode::Dark {
            Mode::Light
        } else {
            Mode::Dark
        };
    }
    pub fn toggle_skin(&mut self) {
        self.skin = if self.skin == Skin::Sky {
            Skin::Default
        } else {
            Skin::Sky
        };
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Face {
    Caption,
    Label,
    #[default]
    Body,
    Strong,
    Lead,
    Title,
    Heading,
    Display,
    Hero,
}
impl Face {
    pub fn metrics(self) -> (i32, i32, bool) {
        match self {
            Self::Caption => (12, 16, false),
            Self::Label => (12, 16, true),
            Self::Body => (16, 24, false),
            Self::Strong => (16, 24, true),
            Self::Lead => (20, 32, true),
            Self::Title => (24, 32, true),
            Self::Heading => (32, 40, true),
            Self::Display => (40, 48, true),
            Self::Hero => (48, 64, true),
        }
    }
}
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub enum Radius {
    None,
    Small,
    #[default]
    Control,
    Panel,
    Large,
    Full,
}
impl Radius {
    pub fn px(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Small => INSET,
            Self::Control => UNIT,
            Self::Panel => UNIT * 2,
            Self::Large => UNIT * 3,
            Self::Full => i32::MAX,
        }
    }
}
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub enum Depth {
    #[default]
    Flat,
    Raised,
    Overlay,
}
impl Depth {
    pub fn shadow(self) -> (i32, f32) {
        match self {
            Self::Flat => (0, 0.),
            Self::Raised => (HAIRLINE, 0.06),
            Self::Overlay => (UNIT, 0.14),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Default,
    Hover,
    Focus,
    Pressed,
    Disabled,
    Invalid,
}
impl State {
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Hover,
        Self::Focus,
        Self::Pressed,
        Self::Disabled,
        Self::Invalid,
    ];
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Area {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn inset(self, n: i32) -> Self {
        Self::new(self.x + n, self.y + n, self.w - 2 * n, self.h - 2 * n)
    }
    pub fn at(self, x: i32, y: i32, w: i32, h: i32) -> Self {
        Self::new(self.x + x, self.y + y, w, h)
    }
    pub fn pixels(self) -> Rect {
        Rect {
            x: self.x * UNIT,
            y: self.y * UNIT,
            w: self.w * UNIT,
            h: self.h * UNIT,
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub(crate) fn inset(self, v: i32) -> Self {
        Self {
            x: self.x + v,
            y: self.y + v,
            w: self.w - v * 2,
            h: self.h - v * 2,
        }
    }
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x as f32
            && x < (self.x + self.w) as f32
            && y >= self.y as f32
            && y < (self.y + self.h) as f32
    }
}
pub fn blend(a: u32, b: u32, amount: f32) -> u32 {
    let mut c = 0;
    for shift in [0, 8, 16] {
        let chan = |x: u32| ((x >> shift) & 255u32) as f32;
        c |= ((chan(a) * (1. - amount) + chan(b) * amount).round() as u32) << shift;
    }
    c
}

/// User-selectable theme mode preference supporting OS Dark/Light tracking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub const fn resolve(self, system_dark: bool) -> Mode {
        match self {
            Self::System => {
                if system_dark {
                    Mode::Dark
                } else {
                    Mode::Light
                }
            }
            Self::Light => Mode::Light,
            Self::Dark => Mode::Dark,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl Theme {
    pub const fn resolve(skin: Skin, pref: ThemeMode, system_dark: bool) -> Self {
        Self::new(skin, pref.resolve(system_dark))
    }
}
