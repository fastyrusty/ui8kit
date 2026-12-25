//! Molecules are built exclusively from atoms.
use crate::*;
use Role::*;
pub fn field(a: Area, label: &str, input: InputProps) -> Molecule {
    let mut m = Molecule::new();
    let id = input.id.clone();
    m.atom(
        Atom::new(a.at(0, 0, a.w, 3), LabelProps { for_: id.clone() })
            .text(label)
            .face(Face::Strong),
    );
    m.atom(Atom::new(a.at(0, 4, a.w, a.h - 4), input).on(&id));
    m
}
pub fn badge(a: Area, value: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(
        text(a, value, Face::Label)
            .align(Align::Center)
            .ink(AccentForeground)
            .fill(Accent)
            .radius(Radius::Full),
    );
    m
}
pub fn alert(a: Area, title: &str, body: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(panel(a, Accent).radius(Radius::Panel));
    m.atom(icon(a.at(2, 2, 3, 3), "circle-check").ink(AccentForeground));
    m.atom(text(a.at(6, 2, a.w - 8, 3), title, Face::Strong).ink(AccentForeground));
    m.atom(text(a.at(6, 5, a.w - 8, 3), body, Face::Caption).ink(AccentForeground));
    m
}
pub fn card(a: Area, title: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(
        panel(a, Card)
            .border(Border)
            .depth(Depth::Raised)
            .radius(Radius::Panel),
    );
    if !title.is_empty() {
        m.atom(text(a.at(3, 2, a.w - 6, 4), title, Face::Strong).ink(CardForeground))
    }
    m
}
pub fn tabs(a: Area, items: &[(&str, &str)], selected: usize) -> Molecule {
    let mut m = Molecule::new();
    m.atom(panel(a, Muted));
    if items.is_empty() {
        return m;
    }
    let w = a.w / items.len() as i32;
    for (i, (label, id)) in items.iter().enumerate() {
        let item = button(a.at(i as i32 * w, 0, w, a.h), label, id).face(Face::Label);
        m.atom(if i == selected {
            item.fill(Card).ink(CardForeground).border(Border)
        } else {
            item.fill(Muted).ink(MutedForeground)
        })
    }
    m
}
pub fn menu(a: Area, items: &[(&str, &str, &str)], selected: &str) -> Molecule {
    let mut m = Molecule::new();
    for (i, (label, glyph, id)) in items.iter().enumerate() {
        let row = button(a.at(0, i as i32 * 6, a.w, 5), label, id)
            .align(Align::Left)
            .face(Face::Body)
            .icon(glyph);
        m.atom(if selected == *id {
            row.fill(SidebarAccent).ink(SidebarAccentForeground)
        } else {
            row.fill(Sidebar).ink(SidebarForeground)
        })
    }
    m
}
pub fn pagination(a: Area, current: usize, total: usize) -> Molecule {
    let mut m = Molecule::new();
    for (x, glyph, id, disabled) in [
        (0, "chevron-left", "prev", current <= 1),
        (a.w - 4, "chevron-right", "next", current >= total),
    ] {
        m.atom(
            button(a.at(x, 0, 4, 4), "", id)
                .icon(glyph)
                .fill(Card)
                .ink(Foreground)
                .border(Border)
                .state(if disabled {
                    State::Disabled
                } else {
                    State::Default
                }),
        )
    }
    m.atom(
        text(
            a.at(4, 0, a.w - 8, 4),
            format!("{current} / {total}"),
            Face::Label,
        )
        .align(Align::Center),
    );
    m
}
pub fn toast(a: Area, message: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(panel(a, Popover).depth(Depth::Overlay).border(Border));
    m.atom(icon(a.at(2, 0, 3, a.h), "circle-check").ink(Chart1));
    m.atom(text(a.at(6, 0, a.w - 11, a.h), message, Face::Body).ink(PopoverForeground));
    m.atom(
        button(a.at(a.w - 5, 1, 4, 4), "", "dismiss")
            .fill(Popover)
            .ink(PopoverForeground)
            .icon("x"),
    );
    m
}
pub fn breadcrumb(a: Area, root: &str, leaf: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(
        Atom::new(
            a.at(0, 0, 10, a.h),
            LinkProps {
                href: "#home".into(),
                ..Default::default()
            },
        )
        .face(Face::Label)
        .text(root)
        .ink(MutedForeground)
        .on("home"),
    );
    m.atom(icon(a.at(10, 0, 3, a.h), "chevron-right").ink(MutedForeground));
    m.atom(text(a.at(14, 0, a.w - 14, a.h), leaf, Face::Label));
    m
}
pub fn avatar(a: Area, initials: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(
        text(a, initials, Face::Label)
            .align(Align::Center)
            .fill(Accent)
            .ink(AccentForeground)
            .radius(Radius::Full),
    );
    m
}

/// Semantic emphasis mapped onto existing color roles. The skin decides the hue.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Positive,
    Warning,
    Critical,
}
impl Tone {
    pub fn role(self) -> Role {
        match self {
            Self::Neutral => MutedForeground,
            Self::Info => Chart1,
            Self::Positive => Chart2,
            Self::Warning => Chart3,
            Self::Critical => Destructive,
        }
    }
}
/// Direction of a change between two periods.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    #[default]
    Flat,
}
impl Trend {
    /// Classify a signed change. Zero and NaN are flat.
    pub fn of(change: f64) -> Self {
        if change > 0. {
            Self::Up
        } else if change < 0. {
            Self::Down
        } else {
            Self::Flat
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Up => "trending-up",
            Self::Down => "trending-down",
            Self::Flat => "minus",
        }
    }
    /// A rise is good news for revenue and bad news for churn.
    pub fn tone(self, higher_is_better: bool) -> Tone {
        match (self, higher_is_better) {
            (Self::Flat, _) => Tone::Neutral,
            (Self::Up, true) | (Self::Down, false) => Tone::Positive,
            _ => Tone::Critical,
        }
    }
}
/// A conservative advance estimate in logical pixels. Adapters clip text and never wrap it.
pub fn text_width(value: &str, face: Face) -> i32 {
    let (size, _, bold) = face.metrics();
    let per_mille = if bold { 600 } else { 560 };
    (value.chars().count() as i32 * size * per_mille + 999) / 1000
}
/// Shorten a single line to the available width with a trailing ellipsis.
pub fn fit(value: &str, width: i32, face: Face) -> String {
    if text_width(value, face) <= width {
        return value.into();
    }
    let room = width - text_width("…", face);
    let mut out = String::new();
    for c in value.chars() {
        out.push(c);
        if text_width(&out, face) > room {
            out.pop();
            break;
        }
    }
    let out = out.trim_end();
    if out.is_empty() {
        if room >= 0 {
            "…".into()
        } else {
            String::new()
        }
    } else {
        format!("{out}…")
    }
}
/// Break text into at most max_lines lines. Explicit line breaks are kept.
pub fn wrap(value: &str, width: i32, face: Face, max_lines: usize) -> Vec<String> {
    let mut lines = vec![];
    for paragraph in value.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && text_width(&format!("{line} {word}"), face) > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ')
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    let more = lines.len() > max_lines;
    lines.truncate(max_lines);
    for line in lines.iter_mut() {
        *line = fit(line, width, face)
    }
    if more && let Some(last) = lines.last_mut() {
        *last = fit(&format!("{}…", last.trim_end_matches('…')), width, face)
    }
    lines
}
/// Up to two initials for an avatar.
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}
/// Grid units needed by a pill that holds one label.
pub fn pill_width(label: &str, padding: i32) -> i32 {
    (text_width(label, Face::Label) + UNIT - 1) / UNIT + padding
}
/// A compact trend pill. The tone colors the icon and the label.
pub fn delta(a: Area, value: &str, trend: Trend, tone: Tone) -> Molecule {
    let mut m = Molecule::new();
    let role = tone.role();
    m.atom(panel(a, Muted).radius(Radius::Full));
    m.atom(icon(a.at(1, 0, 2, a.h), trend.icon()).ink(role));
    if a.w > 4 {
        m.atom(
            text(
                a.at(3, 0, a.w - 4, a.h),
                fit(value, (a.w - 4) * UNIT, Face::Label),
                Face::Label,
            )
            .ink(role),
        );
    }
    m
}
/// A labelled determinate bar from the Progress primitive. Text is preformatted by the host.
pub fn progress(a: Area, label: &str, value: &str, percent: u8, tone: Tone) -> Molecule {
    let mut m = Molecule::new();
    let percent = percent.min(100);
    let mut bar = a;
    if a.h >= 5 {
        let vw = pill_width(value, 1).min(a.w / 2);
        m.atom(text(
            a.at(0, 0, a.w - vw, 3),
            fit(label, (a.w - vw) * UNIT, Face::Body),
            Face::Body,
        ));
        if !value.is_empty() {
            m.atom(text(a.at(a.w - vw, 0, vw, 3), value, Face::Label).align(Align::Right));
        }
        bar = a.at(0, 3, a.w, a.h - 3);
    }
    m.atom(
        Atom::new(
            bar,
            ProgressProps {
                value: percent.to_string(),
                max: "100".into(),
                aria_label: label.into(),
            },
        )
        .ink(if tone == Tone::Neutral {
            Primary
        } else {
            tone.role()
        }),
    );
    m
}
/// One navigation row with an optional count. The host decides which row is active.
pub fn nav_item(
    a: Area,
    label: &str,
    glyph: &str,
    id: &str,
    active: bool,
    count: Option<&str>,
) -> Molecule {
    let mut m = Molecule::new();
    let cw = count.map_or(0, |c| pill_width(c, 2).min(a.w / 3));
    let room = (a.w - cw - if glyph.is_empty() { 4 } else { 8 }) * UNIT;
    let row = button(a, &fit(label, room, Face::Body), id)
        .align(Align::Left)
        .face(Face::Body);
    let row = if glyph.is_empty() {
        row
    } else {
        row.icon(glyph)
    };
    m.atom(if active {
        row.fill(SidebarAccent).ink(SidebarAccentForeground)
    } else {
        row.fill(Sidebar).ink(SidebarForeground)
    });
    if let Some(count) = count {
        let y = (a.h - 3).max(0) / 2;
        m.atom(
            text(a.at(a.w - cw - 1, y, cw, a.h.min(3)), count, Face::Label)
                .align(Align::Center)
                .radius(Radius::Full)
                .fill(if active { SidebarPrimary } else { Muted })
                .ink(if active {
                    SidebarPrimaryForeground
                } else {
                    MutedForeground
                }),
        );
    }
    m
}
/// A removable filter value. The whole pill emits the removal action.
pub fn chip(a: Area, label: &str, id: &str) -> Molecule {
    let mut m = Molecule::new();
    m.atom(
        button(a, "", id)
            .fill(Accent)
            .ink(AccentForeground)
            .radius(Radius::Full),
    );
    if a.w > 5 {
        m.atom(
            text(
                a.at(2, 0, a.w - 5, a.h),
                fit(label, (a.w - 5) * UNIT, Face::Label),
                Face::Label,
            )
            .ink(AccentForeground),
        );
    }
    m.atom(icon(a.at(a.w - 3, 0, 2, a.h), "x").ink(AccentForeground));
    m
}
