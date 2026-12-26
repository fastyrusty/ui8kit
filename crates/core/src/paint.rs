//! Shared presentation of the atomic parts. Adapters draw only these three instructions.
use crate::*;
use Role::*;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
static NEXT_BITMAP_ID: AtomicU64 = AtomicU64::new(1);
#[derive(Clone, Debug)]
pub struct Bitmap {
    id: u64,
    pub width: u32,
    pub height: u32,
    rgba: Arc<[u8]>,
}
impl Bitmap {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        (width > 0
            && height > 0
            && (width as usize)
                .checked_mul(height as usize)?
                .checked_mul(4)?
                == pixels.len())
        .then(|| Self {
            id: NEXT_BITMAP_ID.fetch_add(1, Ordering::Relaxed),
            width,
            height,
            rgba: pixels.into(),
        })
    }
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn pixels(&self) -> &[u8] {
        &self.rgba
    }
}
#[derive(Debug, Clone)]
pub enum Draw {
    Quad {
        color: u32,
        radius: i32,
        line: i32,
        edge: u32,
        opacity: f32,
    },
    Text {
        color: u32,
        value: String,
        face: Face,
        align: Align,
    },
    /// Custom-styled text for canvas documents (arbitrary font family, size, weight, wrapping).
    StyledText {
        color: u32,
        value: String,
        family: Option<String>,
        size: f32,
        line_height: f32,
        weight: u16,
        italic: bool,
        align: Align,
    },
    Image(Bitmap),
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CursorIcon {
    #[default]
    Default,
    Pointer,
    Text,
    Grab,
    Grabbing,
    Crosshair,
    ResizeEW,
    ResizeNS,
    ResizeNWSE,
    ResizeNESW,
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub width: i32,
    pub height: i32,
    commands: Vec<(Rect, Draw)>,
    hits: Vec<(Rect, String)>,
    pub cursor: CursorIcon,
}
#[derive(Default, Debug, Clone)]
pub struct Interaction {
    pub hover: String,
    pub focus: String,
    pub pressed: String,
}
impl Scene {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            commands: Vec::new(),
            hits: Vec::new(),
            cursor: CursorIcon::Default,
        }
    }

    pub fn push(&mut self, rect: Rect, draw: Draw) {
        self.commands.push((rect, draw));
    }

    pub fn push_hit(&mut self, rect: Rect, id: impl Into<String>) {
        self.hits.push((rect, id.into()));
    }

    pub fn set_cursor(&mut self, cursor: CursorIcon) {
        self.cursor = cursor;
    }

    pub fn extend(&mut self, other: Scene) {
        self.commands.extend(other.commands);
        self.hits.extend(other.hits);
    }

    /// Backends may inspect resolved instructions, but only the core can emit them.
    pub fn commands(&self) -> &[(Rect, Draw)] {
        &self.commands
    }
    pub fn into_commands(self) -> Vec<(Rect, Draw)> {
        self.commands
    }
    pub fn hits(&self) -> &[(Rect, String)] {
        &self.hits
    }
    /// Limit pointer and keyboard navigation to the topmost modal layer.
    pub fn focus_from(&mut self, first: &str) {
        if let Some(i) = self.hits.iter().rposition(|(_, id)| id == first) {
            self.hits.drain(..i);
        } else {
            self.hits.clear();
        }
    }
    pub fn hit(&self, x: f32, y: f32) -> &str {
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| r.contains(x, y))
            .map(|(_, s)| s.as_str())
            .unwrap_or("")
    }
    fn quad(&mut self, r: Rect, radius: Radius, color: u32, edge: Option<u32>) {
        if r.w > 0 && r.h > 0 {
            self.commands.push((
                r,
                Draw::Quad {
                    color,
                    radius: radius.px().min(r.w.min(r.h) / 2),
                    line: if edge.is_some() { HAIRLINE } else { 0 },
                    edge: edge.unwrap_or(color),
                    opacity: 1.0,
                },
            ))
        }
    }
    fn label(&mut self, r: Rect, value: &str, face: Face, align: Align, color: u32) {
        if r.w > 0 && !value.is_empty() {
            self.commands.push((
                r,
                Draw::Text {
                    color,
                    value: value.into(),
                    face,
                    align,
                },
            ))
        }
    }
    fn glyph(&mut self, r: Rect, name: &str, size: i32, color: u32) {
        let size = size.min(r.w).min(r.h);
        if size <= 0 {
            return;
        }
        let Some(svg) = crate::icons::lookup_svg(name) else {
            return;
        };
        // Bound glyph cache memory even when custom styles vary.
        type Cache = std::collections::HashMap<(String, i32, u32), Bitmap>;
        thread_local! {static GLYPHS:std::cell::RefCell<Cache>=Default::default();}
        let index = (name.to_string(), size, color);
        let image = GLYPHS.with_borrow_mut(|cache| {
            if cache.len() >= 512 {
                cache.clear()
            }
            cache
                .entry(index)
                .or_insert_with(|| {
                    use resvg::{tiny_skia, usvg};
                    let src = svg.replace("currentColor", &format!("#{color:06x}"));
                    let tree = usvg::Tree::from_data(src.as_bytes(), &Default::default())
                        .expect("valid SVG icon");
                    let mut pix = tiny_skia::Pixmap::new(size as u32, size as u32).unwrap();
                    let src_dim = tree.size().width().max(tree.size().height()).max(1.0);
                    let k = size as f32 / src_dim;
                    resvg::render(
                        &tree,
                        tiny_skia::Transform::from_scale(k, k),
                        &mut pix.as_mut(),
                    );
                    Bitmap::new(size as u32, size as u32, pix.take_demultiplied()).unwrap()
                })
                .clone()
        });
        self.commands
            .push((center(r, size, size), Draw::Image(image)))
    }

    /// Rasterize an embedded or host-registered SVG icon into a centered Draw::Image command.
    pub fn push_icon(&mut self, r: Rect, name: &str, size: i32, color: u32) {
        self.glyph(r, name, size, color);
    }
}
fn center(r: Rect, w: i32, h: i32) -> Rect {
    Rect {
        x: r.x + (r.w - w) / 2,
        y: r.y + (r.h - h) / 2,
        w,
        h,
    }
}
fn inner(r: Rect, v: i32) -> Rect {
    Rect {
        x: r.x + v,
        w: r.w - 2 * v,
        ..r
    }
}
impl Screen {
    pub fn scene(
        &self,
        width: i32,
        height: i32,
        theme: Theme,
        interaction: &Interaction,
        scroll_units: i32,
    ) -> Scene {
        let mut out = Scene {
            width,
            height,
            commands: vec![],
            hits: vec![],
            cursor: CursorIcon::Default,
        };
        out.quad(
            Rect {
                x: 0,
                y: 0,
                w: width,
                h: height,
            },
            Radius::None,
            theme.color(Background),
            None,
        );
        for atom in self.atoms() {
            let mut r = atom.area.pixels();
            r.y -= scroll_units * UNIT;
            if r.w <= 0
                || r.h <= 0
                || atom.props.get("Type") == "hidden"
                || (atom.props.part == Part::Dialog && !atom.props.flag("Open"))
            {
                continue;
            }
            let id = &atom.action;
            let state = if atom.disabled() {
                State::Disabled
            } else if !id.is_empty() && interaction.pressed == *id {
                State::Pressed
            } else if atom.props.get("AriaInvalid") == "true" || atom.state == State::Invalid {
                State::Invalid
            } else if !id.is_empty() && interaction.focus == *id {
                State::Focus
            } else if !id.is_empty() && interaction.hover == *id {
                State::Hover
            } else if atom.props.flag("Pressed") {
                State::Pressed
            } else {
                atom.state
            };
            if !id.is_empty() && !atom.disabled() && !atom.props.flag("ReadOnly") {
                out.hits.push((r, id.clone()))
            }
            if r.y + r.h > 0 && r.y < height {
                out.atom(atom, r, state, theme)
            }
        }
        out
    }
}
impl Scene {
    fn atom(&mut self, a: &Atom, r: Rect, state: State, theme: Theme) {
        use Part::*;
        let p = &a.props;
        let surface = theme.color(Background);
        let c = |role| {
            if state == State::Disabled {
                blend(theme.color(role), surface, 0.55)
            } else {
                theme.color(role)
            }
        };
        let mut fill = a.fill.or(match p.part {
            Button => Some(Primary),
            Input | Textarea | Select | Form | Dialog => Some(Card),
            Image | Box => Some(Muted),
            _ => None,
        });
        let mut border = a.border.or(match p.part {
            Input | Textarea | Select | Dialog => Some(Border),
            _ => None,
        });
        let mut ink = c(a.ink.unwrap_or(match p.part {
            Button => PrimaryForeground,
            Link => AccentForeground,
            _ => Foreground,
        }));
        let mut bg = c(fill.unwrap_or(Background));
        match state {
            State::Hover | State::Pressed => {
                let ratio = if state == State::Hover { 0.10 } else { 0.20 };
                bg = blend(bg, ink, ratio);
                fill = Some(Background)
            }
            State::Invalid | State::Focus => {
                let color = if state == State::Invalid {
                    Destructive
                } else {
                    Ring
                };
                self.quad(r.inset(-RING), a.radius, c(color), None);
                border = None;
                fill = Some(Background)
            }
            _ => {}
        }
        if fill.is_some() || border.is_some() {
            let (shift, opacity) = a.depth.shadow();
            if shift > 0 {
                self.quad(
                    Rect {
                        y: r.y + shift,
                        ..r
                    },
                    a.radius,
                    blend(surface, c(Foreground), opacity),
                    None,
                )
            }
            self.quad(r, a.radius, bg, border.map(c));
        }
        let md = ICON_SIZES[2];
        let sm = ICON_SIZES[1];
        let lg = ICON_SIZES[3];
        let s = &a.content;
        match p.part {
            Icon => {
                let idx = match p.get("Size") {
                    "xs" => 0,
                    "sm" => 1,
                    "lg" => 3,
                    "xl" => 4,
                    _ => 2,
                };
                self.glyph(r, &a.symbol, ICON_SIZES[idx], ink)
            }
            Image | Picture => {
                if let Some(b) = &a.image {
                    self.commands.push((r, Draw::Image(b.clone())))
                } else {
                    self.glyph(r, "image", lg, ink)
                }
            }
            Input | Textarea | Select => {
                let mut line = inner(r, UNIT * 2);
                let v = p.get("Value");
                let mut label = if p.get("Type") == "password" {
                    "•".repeat(v.chars().count())
                } else if let Some(item) = p.options.iter().find(|i| i.value == v) {
                    item.label.clone()
                } else {
                    v.to_owned()
                };
                if label.is_empty() {
                    ink = c(MutedForeground);
                    label = p.get("Placeholder").into()
                }
                if !a.symbol.is_empty() {
                    self.glyph(Rect { w: md, ..line }, &a.symbol, sm, ink);
                    line.x += lg + INSET;
                    line.w -= lg + INSET
                }
                if p.part == Select {
                    self.glyph(
                        Rect {
                            x: line.x + line.w - sm,
                            w: sm,
                            ..line
                        },
                        "chevron-down",
                        sm,
                        ink,
                    );
                    line.w -= lg;
                }
                if p.part == Textarea {
                    line.y += UNIT;
                    line.h -= 2 * UNIT;
                }
                self.label(line, &label, a.face, a.align, ink)
            }
            Checkbox | Radio | Switch => {
                let on = p.flag("Checked");
                let switch = p.part == Switch;
                let w = if switch { UNIT * 5 } else { md };
                let h = if switch { lg } else { md };
                let k = center(if s.is_empty() { r } else { Rect { w, ..r } }, w, h);
                let round = if p.part == Checkbox {
                    Radius::Small
                } else {
                    Radius::Full
                };
                self.quad(
                    k,
                    round,
                    c(if on {
                        Primary
                    } else if switch {
                        Border
                    } else {
                        Card
                    }),
                    Some(c(if on { Primary } else { Border })),
                );
                if switch {
                    self.quad(
                        Rect {
                            x: k.x + if on { w - h + INSET } else { INSET },
                            y: k.y + INSET,
                            w: sm,
                            h: sm,
                        },
                        Radius::Full,
                        c(if on { PrimaryForeground } else { Card }),
                        None,
                    )
                } else if on {
                    if p.part == Radio {
                        self.quad(k.inset(INSET), Radius::Full, c(PrimaryForeground), None)
                    } else {
                        self.glyph(k, "check", sm, c(PrimaryForeground))
                    }
                }
                let offset = w + UNIT;
                self.label(
                    Rect {
                        x: r.x + offset,
                        w: r.w - offset,
                        ..r
                    },
                    s,
                    a.face,
                    a.align,
                    ink,
                )
            }
            Meter | Progress => {
                let number = |key, fallback| {
                    p.get(key)
                        .parse::<f32>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .unwrap_or(fallback)
                };
                let low = number("Min", 0.);
                let span = number("Max", 1.) - low;
                let ratio = if span > 0. {
                    ((number("Value", low) - low) / span).clamp(0., 1.)
                } else {
                    0.
                };
                let track = center(r, r.w, UNIT);
                let steps = (track.w / INSET) as f32;
                self.quad(track, Radius::Full, c(Border), None);
                self.quad(
                    Rect {
                        w: (steps * ratio).round() as i32 * INSET,
                        ..track
                    },
                    Radius::Full,
                    c(a.ink
                        .unwrap_or(if p.part == Meter { Chart1 } else { Primary })),
                    None,
                )
            }
            Separator if a.guide => {
                let line = if p.get("Orientation") == "vertical" {
                    Rect { w: HAIRLINE, ..r }
                } else {
                    Rect { h: HAIRLINE, ..r }
                };
                self.commands.push((
                    line,
                    Draw::Quad {
                        color: c(Ring),
                        radius: 0,
                        line: 0,
                        edge: 0,
                        opacity: GUIDE_OPACITY,
                    },
                ));
            }
            Separator => self.quad(
                if p.get("Orientation") == "vertical" {
                    center(r, HAIRLINE, r.h)
                } else {
                    center(r, r.w, HAIRLINE)
                },
                Radius::None,
                c(a.ink.unwrap_or(Border)),
                None,
            ),
            Disclosure => {
                self.glyph(
                    Rect { w: sm, ..r },
                    if p.flag("Open") {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    },
                    sm,
                    ink,
                );
                self.label(
                    Rect {
                        x: r.x + lg,
                        w: r.w - lg,
                        ..r
                    },
                    s,
                    a.face,
                    a.align,
                    ink,
                )
            }
            Source => {}
            _ => {
                let mut line = r;
                if !a.symbol.is_empty() {
                    if s.is_empty() {
                        self.glyph(r, &a.symbol, md, ink);
                        return;
                    }
                    self.glyph(
                        Rect {
                            x: r.x + UNIT * 2,
                            w: md,
                            ..r
                        },
                        &a.symbol,
                        md,
                        ink,
                    );
                    line.x += UNIT * 6;
                    line.w -= UNIT * 7;
                }
                self.label(line, s, a.face, a.align, ink);
            }
        }
    }
}
