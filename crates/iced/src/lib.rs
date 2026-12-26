//! Iced backend for UI8Kit.
//!
//! With the default `gpu` feature the window renders with wgpu and falls back to
//! tiny-skia on the CPU when no GPU adapter is available. Set
//! `ICED_BACKEND=tiny-skia` (or call [`use_software_renderer`]) to force the CPU.
//! Headless captures always use tiny-skia, so they match on every machine.

use iced::{
    Border, Color, Element, Font, Length, Pixels, Point, Rectangle, Renderer, Size,
    advanced::{
        Layout, Renderer as _, Widget, image, image::Renderer as _, layout, mouse, renderer,
        renderer::Headless, text, text::Renderer as _, widget::Tree,
    },
};
use ui8kit_core::*;


static EXTRA_FONTS: std::sync::OnceLock<std::sync::Mutex<Vec<&'static [u8]>>> =
    std::sync::OnceLock::new();
static INTERNED_FAMILIES: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashSet<&'static str>>,
> = std::sync::OnceLock::new();

fn intern_family(name: &str) -> &'static str {
    let set = INTERNED_FAMILIES
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
    let mut guard = set.lock().unwrap();
    if let Some(&existing) = guard.get(name) {
        return existing;
    }
    let leaked: &'static str = Box::leak(name.to_string().into_boxed_str());
    guard.insert(leaked);
    leaked
}

/// Register a TTF/OTF font from raw bytes for both live windows and headless captures.
pub fn register_font_bytes(bytes: Vec<u8>) {
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let list = EXTRA_FONTS.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    list.lock().unwrap().push(leaked);
    if let Ok(mut fonts) = iced_graphics::text::font_system().write() {
        fonts.load_font(std::borrow::Cow::Borrowed(leaked));
    }
}

/// Recursively load all `.ttf`, `.otf`, and `.ttc` font files from `dir`.
pub fn load_fonts_from_dir(dir: &std::path::Path) -> usize {
    let mut count = 0usize;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            count += load_fonts_from_dir(&path);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc")
            && let Ok(bytes) = std::fs::read(&path)
        {
            register_font_bytes(bytes);
            count += 1;
        }
    }
    count
}

fn map_weight(weight: u16) -> iced::font::Weight {
    match weight {
        0..=150 => iced::font::Weight::Thin,
        151..=250 => iced::font::Weight::ExtraLight,
        251..=350 => iced::font::Weight::Light,
        351..=450 => iced::font::Weight::Normal,
        451..=550 => iced::font::Weight::Medium,
        551..=650 => iced::font::Weight::Semibold,
        651..=750 => iced::font::Weight::Bold,
        751..=850 => iced::font::Weight::ExtraBold,
        _ => iced::font::Weight::Black,
    }
}

fn color(rgb: u32) -> Color {
    Color::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Detect whether the host operating system currently prefers dark mode.
pub fn system_is_dark() -> bool {
    matches!(dark_light::detect(), Ok(dark_light::Mode::Dark))
}

/// System clipboard backed by `arboard`, falling back to `MemoryClipboard` in
/// headless environments without a display server.
pub struct SystemClipboard {
    native: Option<arboard::Clipboard>,
    fallback: MemoryClipboard,
}

impl Default for SystemClipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemClipboard {
    pub fn new() -> Self {
        Self {
            native: arboard::Clipboard::new().ok(),
            fallback: MemoryClipboard::default(),
        }
    }

    pub fn is_native(&self) -> bool {
        self.native.is_some()
    }
}

impl Clipboard for SystemClipboard {
    fn get_text(&mut self) -> Result<String, ClipboardError> {
        if let Some(cb) = self.native.as_mut() {
            cb.get_text()
                .map_err(|e| ClipboardError::new(e.to_string()))
        } else {
            self.fallback.get_text()
        }
    }

    fn set_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        if let Some(cb) = self.native.as_mut() {
            cb.set_text(text.to_owned())
                .map_err(|e| ClipboardError::new(e.to_string()))
        } else {
            self.fallback.set_text(text)
        }
    }
}

/// Runtime frame timing and renderer diagnostics captured during `Surface::draw`.
#[derive(Debug, Clone, Copy)]
pub struct FrameStats {
    pub draw_ms: f32,
    pub fps: f32,
    pub commands: usize,
    pub texts: usize,
    pub backend: &'static str,
}

impl Default for FrameStats {
    fn default() -> Self {
        Self {
            draw_ms: 0.0,
            fps: 0.0,
            commands: 0,
            texts: 0,
            backend: renderers(),
        }
    }
}

struct FrameClock {
    stats: FrameStats,
    last_draw: Option<std::time::Instant>,
}

static FRAME_CLOCK: std::sync::OnceLock<std::sync::Mutex<FrameClock>> = std::sync::OnceLock::new();

fn record_frame_stats(draw_ms: f32, commands: usize, texts: usize, backend: &'static str) {
    let lock = FRAME_CLOCK.get_or_init(|| {
        std::sync::Mutex::new(FrameClock {
            stats: FrameStats::default(),
            last_draw: None,
        })
    });
    if let Ok(mut clock) = lock.lock() {
        let now = std::time::Instant::now();
        let fps = if let Some(prev) = clock.last_draw {
            let dt = now.duration_since(prev).as_secs_f32();
            if dt > 0.0005 && dt < 2.0 {
                let inst = (1.0 / dt).min(240.0);
                if clock.stats.fps > 0.1 {
                    clock.stats.fps * 0.8 + inst * 0.2
                } else {
                    inst
                }
            } else {
                clock.stats.fps
            }
        } else {
            0.0
        };
        clock.last_draw = Some(now);
        clock.stats = FrameStats {
            draw_ms,
            fps,
            commands,
            texts,
            backend,
        };
    }
}

/// Return the most recent frame timing and active backend info.
pub fn last_frame_stats() -> FrameStats {
    FRAME_CLOCK
        .get()
        .and_then(|m| m.lock().ok().map(|c| c.stats))
        .unwrap_or_default()
}

fn cached_image_handle(bitmap: &Bitmap) -> image::Handle {
    thread_local! {
        static HANDLES: std::cell::RefCell<std::collections::HashMap<u64, image::Handle>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    HANDLES.with_borrow_mut(|cache| {
        if cache.len() >= 512 {
            cache.clear();
        }
        cache
            .entry(bitmap.id())
            .or_insert_with(|| {
                image::Handle::from_rgba(
                    bitmap.width,
                    bitmap.height,
                    bitmap.pixels().to_vec(),
                )
            })
            .clone()
    })
}

struct Surface(Scene);

impl Widget<Event, iced::Theme, Renderer> for Surface {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn mouse_interaction(
        &self,
        _state: &iced::advanced::widget::Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        use ui8kit_core::CursorIcon;
        match self.0.cursor {
            CursorIcon::Default => mouse::Interaction::Idle,
            CursorIcon::Pointer => mouse::Interaction::Pointer,
            CursorIcon::Text => mouse::Interaction::Text,
            CursorIcon::Grab => mouse::Interaction::Grab,
            CursorIcon::Grabbing => mouse::Interaction::Grabbing,
            CursorIcon::Crosshair => mouse::Interaction::Crosshair,
            CursorIcon::ResizeEW => mouse::Interaction::ResizingHorizontally,
            CursorIcon::ResizeNS => mouse::Interaction::ResizingVertically,
            CursorIcon::ResizeNWSE => mouse::Interaction::ResizingDiagonallyDown,
            CursorIcon::ResizeNESW => mouse::Interaction::ResizingDiagonallyUp,
        }
    }

    fn draw(
        &self,
        _: &Tree,
        r: &mut Renderer,
        _: &iced::Theme,
        _: &renderer::Style,
        _: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let t0 = std::time::Instant::now();
        let mut texts = 0usize;
        for (rect, command) in self.0.commands() {
            let b = Rectangle {
                x: rect.x as f32,
                y: rect.y as f32,
                width: rect.w as f32,
                height: rect.h as f32,
            };
            let Some(clip) = viewport.intersection(&b) else {
                continue;
            };
            match command {
                Draw::Quad {
                    color: fill,
                    opacity,
                    edge,
                    line,
                    radius,
                } => r.fill_quad(
                    renderer::Quad {
                        bounds: b,
                        border: Border {
                            color: color(*edge),
                            width: *line as f32,
                            radius: (*radius as f32).into(),
                        },
                        ..Default::default()
                    },
                    Color {
                        a: *opacity,
                        ..color(*fill)
                    },
                ),
                Draw::Image(bitmap) => r.draw_image(
                    image::Image::new(cached_image_handle(bitmap)),
                    b,
                    clip,
                ),
                Draw::Text {
                    color: ink,
                    value,
                    face,
                    align,
                } => {
                    texts += 1;
                    let (size, leading, bold) = face.metrics();
                    let (x, align_x) = match align {
                        Align::Left => (b.x, text::Alignment::Left),
                        Align::Center => (b.center_x(), text::Alignment::Center),
                        Align::Right => (b.x + b.width, text::Alignment::Right),
                    };
                    let font = Font {
                        weight: if bold {
                            iced::font::Weight::Semibold
                        } else {
                            iced::font::Weight::Normal
                        },
                        ..Font::with_name(SANS)
                    };
                    r.fill_text(
                        text::Text {
                            content: value.clone(),
                            bounds: b.size(),
                            font,
                            size: Pixels(size as f32),
                            line_height: text::LineHeight::Absolute(Pixels(leading as f32)),
                            align_x,
                            align_y: iced::alignment::Vertical::Center,
                            shaping: if value.is_ascii() {
                                text::Shaping::Basic
                            } else {
                                text::Shaping::Advanced
                            },
                            wrapping: text::Wrapping::None,
                        },
                        Point::new(x, b.center_y()),
                        color(*ink),
                        clip,
                    )
                }
                Draw::StyledText {
                    color: ink,
                    value,
                    family,
                    size,
                    line_height,
                    weight,
                    italic,
                    align,
                } => {
                    texts += 1;
                    let (x, align_x) = match align {
                        Align::Left => (b.x, text::Alignment::Left),
                        Align::Center => (b.center_x(), text::Alignment::Center),
                        Align::Right => (b.x + b.width, text::Alignment::Right),
                    };
                    let fam_name = family
                        .as_deref()
                        .filter(|s| !s.is_empty())
                        .map(intern_family)
                        .unwrap_or(SANS);
                    let font = Font {
                        weight: map_weight(*weight),
                        style: if *italic {
                            iced::font::Style::Italic
                        } else {
                            iced::font::Style::Normal
                        },
                        ..Font::with_name(fam_name)
                    };
                    let px = (*size).max(4.0);
                    let lh = if *line_height > 0.0 {
                        *line_height
                    } else {
                        px * 1.25
                    };
                    r.fill_text(
                        text::Text {
                            content: value.clone(),
                            bounds: b.size(),
                            font,
                            size: Pixels(px),
                            line_height: text::LineHeight::Absolute(Pixels(lh)),
                            align_x,
                            align_y: iced::alignment::Vertical::Top,
                            shaping: if value.is_ascii() {
                                text::Shaping::Basic
                            } else {
                                text::Shaping::Advanced
                            },
                            wrapping: text::Wrapping::WordOrGlyph,
                        },
                        Point::new(x, b.y),
                        color(*ink),
                        clip,
                    )
                }
            }
        }
        #[cfg(feature = "gpu")]
        let backend = match r {
            Renderer::Primary(_) => "wgpu (GPU)",
            Renderer::Secondary(_) => "tiny-skia (CPU fallback)",
        };
        #[cfg(not(feature = "gpu"))]
        let backend = "tiny-skia (CPU)";
        record_frame_stats(
            t0.elapsed().as_secs_f32() * 1000.0,
            self.0.commands().len(),
            texts,
            backend,
        );
    }
}

fn view<A: Application>(app: &A) -> Element<'_, Event> {
    Element::new(Surface(app.scene()))
}

fn convert_modifiers(m: iced::keyboard::Modifiers) -> Modifiers {
    Modifiers {
        shift: m.shift(),
        ctrl: m.control(),
        alt: m.alt(),
        meta: m.logo(),
    }
}

fn convert_button(button: mouse::Button) -> Option<MouseButton> {
    match button {
        mouse::Button::Left => Some(MouseButton::Left),
        mouse::Button::Right => Some(MouseButton::Right),
        mouse::Button::Middle => Some(MouseButton::Middle),
        _ => None,
    }
}

fn convert_named(named: iced::keyboard::key::Named) -> Option<&'static str> {
    use iced::keyboard::key::Named;
    Some(match named {
        Named::Enter => "Enter",
        Named::Tab => "Tab",
        Named::Escape => "Escape",
        Named::Backspace => "Backspace",
        Named::Delete => "Delete",
        Named::Space => "Space",
        Named::ArrowLeft => "ArrowLeft",
        Named::ArrowRight => "ArrowRight",
        Named::ArrowUp => "ArrowUp",
        Named::ArrowDown => "ArrowDown",
        Named::Home => "Home",
        Named::End => "End",
        Named::F1 => "F1",
        Named::F2 => "F2",
        Named::F3 => "F3",
        Named::F4 => "F4",
        Named::F5 => "F5",
        Named::F6 => "F6",
        Named::F7 => "F7",
        Named::F8 => "F8",
        Named::F9 => "F9",
        Named::F10 => "F10",
        Named::F11 => "F11",
        Named::F12 => "F12",
        _ => return None,
    })
}

fn convert(e: iced::Event) -> Option<Event> {
    use iced::{
        Event as E,
        keyboard::{self, Key},
    };
    Some(match e {
        E::Mouse(mouse::Event::CursorMoved { position }) => Event::Move(position.x, position.y),
        E::Mouse(mouse::Event::CursorLeft) => Event::Move(-1., -1.),
        E::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Event::Down,
        E::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Event::Up,
        E::Mouse(mouse::Event::ButtonPressed(b)) => Event::MouseDown(convert_button(b)?),
        E::Mouse(mouse::Event::ButtonReleased(b)) => Event::MouseUp(convert_button(b)?),
        E::Mouse(mouse::Event::WheelScrolled { delta }) => match delta {
            mouse::ScrollDelta::Lines { x, y } => {
                if x.abs() > 0.01 {
                    Event::ScrollDelta(-x * 32., -y * 32.)
                } else {
                    Event::Scroll((-y * 4.).round() as i32)
                }
            }
            mouse::ScrollDelta::Pixels { x, y } => {
                if x.abs() > 0.01 {
                    Event::ScrollDelta(-x, -y)
                } else {
                    Event::Scroll((-y / UNIT as f32).round() as i32)
                }
            }
        },
        E::Window(iced::window::Event::Resized(s)) => {
            Event::Resize(s.width as i32, s.height as i32)
        }
        E::Window(iced::window::Event::FileDropped(path)) => Event::FileDropped(path),
        E::Keyboard(keyboard::Event::ModifiersChanged(m)) => {
            Event::ModifiersChanged(convert_modifiers(m))
        }
        E::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            text,
            ..
        }) => {
            let mods = convert_modifiers(modifiers);
            let key_name = match &key {
                Key::Named(n) => convert_named(*n).map(str::to_string),
                Key::Character(c) => Some(c.to_string()),
                Key::Unidentified => None,
            };
            let text_str = text.map(|t| t.to_string());
            if mods.command() || mods.alt {
                Event::KeyPress {
                    key: key_name?,
                    text: text_str,
                    modifiers: mods,
                }
            } else if let Some(name) = key_name {
                if matches!(
                    name.as_str(),
                    "Enter" | "Tab" | "Escape" | "Backspace" | "Delete" | "ArrowLeft"
                        | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End"
                        | "F1" | "F2" | "F3" | "F4" | "F5" | "F6"
                        | "F7" | "F8" | "F9" | "F10" | "F11" | "F12"
                ) {
                    Event::Key(name)
                } else if let Some(t) = text_str {
                    Event::Key(t)
                } else {
                    Event::Key(name)
                }
            } else {
                Event::Key(text_str?)
            }
        }
        E::Keyboard(keyboard::Event::KeyReleased { key, .. }) => {
            let key_name = match &key {
                Key::Named(n) => convert_named(*n).map(str::to_string),
                Key::Character(c) => Some(c.to_string()),
                Key::Unidentified => None,
            };
            Event::KeyUp(key_name?)
        }
        E::InputMethod(im) => match im {
            iced::advanced::input_method::Event::Opened => Event::Ime(ImeEvent::Enabled),
            iced::advanced::input_method::Event::Preedit(text, cursor) => {
                Event::Ime(ImeEvent::Preedit {
                    text,
                    cursor: cursor.map(|r| (r.start, r.end)),
                })
            }
            iced::advanced::input_method::Event::Commit(text) => Event::Ime(ImeEvent::Commit(text)),
            iced::advanced::input_method::Event::Closed => Event::Ime(ImeEvent::Disabled),
        },
        _ => return None,
    })
}

/// The renderers this build can open windows with, in order of preference.
pub fn renderers() -> &'static str {
    if cfg!(feature = "gpu") {
        "wgpu (GPU), tiny-skia (CPU fallback)"
    } else {
        "tiny-skia (CPU)"
    }
}

/// Force the tiny-skia CPU renderer for windows opened later. Call it at the
/// start of main, before other threads exist.
pub fn use_software_renderer() {
    // SAFETY: called during single-threaded startup, before Iced or any other
    // code spawns threads that read the environment.
    unsafe { std::env::set_var("ICED_BACKEND", "tiny-skia") }
}

pub fn run<A: Application + Clone>(app: A) -> Result<(), String> {
    run_with_title("UI8Kit", app)
}

pub fn run_with_title<A: Application + Clone>(title: &'static str, app: A) -> Result<(), String> {
    let scene = app.scene();
    iced::application(
        move || app.clone(),
        |state: &mut A, event| state.update(event),
        view::<A>,
    )
    .title(title)
    .font(REGULAR)
    .font(SEMIBOLD)
    .window(iced::window::Settings {
        size: Size::new(scene.width as f32, scene.height as f32),
        min_size: Some(Size::new(PHONE as f32, PHONE as f32)),
        ..Default::default()
    })
    .subscription(|_| iced::event::listen_with(|e, _, _| convert(e)))
    .run()
    .map_err(|e| e.to_string())
}

/// Render a frame into packed RGB bytes with the same widget as the desktop app.
pub fn capture(scene: Scene) -> Result<Vec<u8>, String> {
    use iced_runtime::UserInterface;
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        let mut fonts = iced_graphics::text::font_system().write().unwrap();
        for f in [REGULAR, SEMIBOLD] {
            fonts.load_font(std::borrow::Cow::Borrowed(f))
        }
    });
    if let Some(extra) = EXTRA_FONTS.get()
        && let Ok(mut fonts) = iced_graphics::text::font_system().write()
    {
        for &bytes in extra.lock().unwrap().iter() {
            fonts.load_font(std::borrow::Cow::Borrowed(bytes));
        }
    }
    let (w, h) = (scene.width, scene.height);
    let (font, size) = (Font::with_name(SANS), Pixels(Face::Body.metrics().0 as f32));
    #[cfg(feature = "gpu")]
    let mut renderer = Renderer::Secondary(iced_tiny_skia::Renderer::new(font, size));
    #[cfg(not(feature = "gpu"))]
    let mut renderer = Renderer::new(font, size);
    let mut ui = UserInterface::build(
        Element::new(Surface(scene)),
        Size::new(w as f32, h as f32),
        Default::default(),
        &mut renderer,
    );
    ui.draw(
        &mut renderer,
        &iced::Theme::Light,
        &Default::default(),
        mouse::Cursor::Unavailable,
    );
    let rgba = renderer.screenshot(Size::new(w as u32, h as u32), 1., Color::WHITE);
    Ok(rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| p[..3].iter().copied())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_logical_coordinates_and_pointer_buttons() {
        let event = iced::Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(32., 48.),
        });
        assert!(matches!(convert(event), Some(Event::Move(32., 48.))));
        assert!(matches!(
            convert(iced::Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left
            ))),
            Some(Event::Down)
        ));
        assert!(matches!(
            convert(iced::Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left
            ))),
            Some(Event::Up)
        ));
        assert!(matches!(
            convert(iced::Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Right
            ))),
            Some(Event::MouseDown(MouseButton::Right))
        ));
    }

    #[test]
    fn translates_ime_events() {
        assert_eq!(
            convert(iced::Event::InputMethod(
                iced::advanced::input_method::Event::Commit("hello".into())
            )),
            Some(Event::Ime(ImeEvent::Commit("hello".into())))
        );
    }

    #[test]
    fn translates_f3_key_and_caches_bitmap_handles() {
        let ev = iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::F3),
            modified_key: iced::keyboard::Key::Named(iced::keyboard::key::Named::F3),
            physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::F3),
            location: iced::keyboard::Location::Standard,
            modifiers: iced::keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        assert_eq!(convert(ev), Some(Event::Key("F3".into())));
        let b1 = Bitmap::new(2, 2, vec![255; 16]).unwrap();
        let b2 = b1.clone();
        assert_eq!(b1.id(), b2.id());
        let h1 = cached_image_handle(&b1);
        let h2 = cached_image_handle(&b2);
        assert_eq!(h1, h2);
    }
}
