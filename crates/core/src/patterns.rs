//! Reusable organisms. All coordinates are in units of the design grid.
use crate::{components::*, *};
use Role::*;

pub fn brand(a: Area, name: &str) -> Organism {
    let mut o = Organism::new();
    o.atom(button(a.at(0, 0, 5, 5), "", "home").icon("layers"));
    o.atom(text(a.at(7, 0, a.w - 7, 5), name, Face::Lead));
    o
}
pub fn nav_bar(a: Area, theme: Theme, compact: bool, name: &str) -> Organism {
    nav_bar_at(a, theme, compact, name, "Overview")
}
/// The top bar with the current page name as the breadcrumb leaf.
pub fn nav_bar_at(a: Area, theme: Theme, compact: bool, name: &str, page: &str) -> Organism {
    let mut o = Organism::new();
    if compact {
        o.atom(
            button(a.at(2, 2, 5, 5), "", "menu")
                .icon("menu")
                .fill(Background)
                .ink(Foreground),
        );
        o.atom(text(a.at(8, 2, 14, 5), name, Face::Strong))
    } else {
        o.molecule(breadcrumb(a.at(4, 2, 32, 5), "Workspace", page));
        o.atom(
            button(a.at(a.w - 60, 2, 34, 5), "Search library", "search")
                .align(Align::Left)
                .face(Face::Body)
                .icon("search")
                .fill(Muted)
                .ink(MutedForeground),
        );
    }
    for (offset, icon, id) in [
        (21, "palette", "skin"),
        (
            15,
            if theme.mode == Mode::Dark {
                "sun"
            } else {
                "moon"
            },
            "mode",
        ),
        (8, "layers", "login"),
    ] {
        let item = button(a.at(a.w - offset, 2, 5, 5), "", id);
        o.atom(if id == "login" {
            item.text("AJ").face(Face::Label).radius(Radius::Full)
        } else {
            item.icon(icon).fill(Background).ink(Foreground)
        })
    }
    o.atom(separator(a.at(0, 9, a.w, 1)));
    o
}
/// The gallery sidebar with its demo sections. Cabinets use [crate::cabinet::cabinet_sidebar].
pub fn sidebar(a: Area, active: &str, pages: &[(&str, &str, &str)]) -> Organism {
    let mut o = Organism::new();
    o.atom(panel(a, Sidebar).radius(Radius::None));
    o.atom(
        Atom::new(
            a.at(a.w - 1, 0, 1, a.h),
            SeparatorProps {
                orientation: "vertical".into(),
                ..Default::default()
            },
        )
        .ink(SidebarBorder),
    );
    o.atom(text(a.at(4, 14, a.w - 6, 3), "WORKSPACE", Face::Label).ink(MutedForeground));
    o.molecule(menu(
        a.at(2, 19, a.w - 5, 30),
        &pages[..pages.len().min(3)],
        active,
    ));
    o.atom(text(a.at(4, 42, a.w - 6, 3), "DESIGN SYSTEM", Face::Label).ink(MutedForeground));
    o.molecule(menu(
        a.at(2, 47, a.w - 5, 12),
        &pages[pages.len().min(3)..pages.len().min(5)],
        active,
    ));
    if pages.len() > 5 && a.h >= 104 {
        o.atom(text(a.at(4, 62, a.w - 6, 3), "CABINET", Face::Label).ink(MutedForeground));
        o.molecule(menu(
            a.at(2, 67, a.w - 5, 18),
            &pages[5..pages.len().min(8)],
            active,
        ));
    }
    o.atom(text(
        a.at(4, a.h - 9, a.w - 6, 3),
        "UI8Kit Rust",
        Face::Strong,
    ));
    o.atom(
        text(
            a.at(4, a.h - 6, a.w - 6, 3),
            concat!("Version ", env!("CARGO_PKG_VERSION")),
            Face::Caption,
        )
        .ink(MutedForeground),
    );
    o
}
/// The gallery orders table. Cabinets use [crate::views::table::data_table_view].
pub fn data_table(
    a: Area,
    rows: &[(&str, &str, &str, &str)],
    page: usize,
    total: usize,
) -> Organism {
    let mut o = Organism::new();
    o.molecule(card(a, "Recent orders"));
    o.molecule(pagination(a.at(a.w - 21, 2, 18, 4), page, total));
    let mobile = a.w < 70;
    for (i, (name, product, status, amount)) in rows.iter().enumerate() {
        let y = 8 + i as i32 * 7;
        o.atom(separator(a.at(3, y - 1, a.w - 6, 1)));
        let initials = name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .collect::<String>();
        o.molecule(avatar(a.at(3, y + 1, 4, 4), &initials));
        if mobile {
            o.atom(text(a.at(9, y, 18, 3), *name, Face::Label));
            o.atom(text(a.at(9, y + 3, 18, 2), *product, Face::Caption).ink(MutedForeground));
        } else {
            o.atom(text(a.at(9, y, 21, 6), *name, Face::Body));
            o.atom(text(a.at(a.w / 3, y, a.w / 4, 6), *product, Face::Body).ink(MutedForeground));
            o.molecule(badge(a.at(a.w * 3 / 5, y + 2, 12, 3), status));
        }
        o.atom(text(a.at(a.w - 16, y, 13, 6), *amount, Face::Strong).align(Align::Right));
    }
    o
}
pub fn empty_state(a: Area, title: &str, details: &str) -> Organism {
    empty_state_with(a, "folder", title, details, None)
}
/// An empty collection with an optional icon and call to action (label, action ID).
/// Allocate at least 25 rows when an action is present.
pub fn empty_state_with(
    a: Area,
    glyph: &str,
    title: &str,
    details: &str,
    action: Option<(&str, &str)>,
) -> Organism {
    let mut o = Organism::new();
    o.molecule(card(a, ""));
    if !glyph.is_empty() {
        o.atom(
            icon(a.at(a.w / 2 - 3, 3, 6, 6), glyph)
                .fill(Accent)
                .ink(AccentForeground),
        );
    }
    if let Some((label, id)) = action {
        let w = pill_width(label, 4).min(a.w - 4);
        o.atom(button(a.at((a.w - w) / 2, 19, w, 5), label, id));
    }
    o.atom(text(a.at(1, 10, a.w - 2, 4), title, Face::Lead).align(Align::Center));
    o.atom(
        text(a.at(1, 14, a.w - 2, 3), details, Face::Caption)
            .align(Align::Center)
            .ink(MutedForeground),
    );
    o
}
pub fn stepper(a: Area, steps: &[&str], active: usize) -> Organism {
    let mut o = Organism::new();
    let w = a.w / steps.len().max(1) as i32;
    for (i, name) in steps.iter().enumerate() {
        let x = i as i32 * w;
        o.atom(
            text(a.at(x, 0, w, 4), *name, Face::Label).ink(if i == active {
                Foreground
            } else {
                MutedForeground
            }),
        );
        o.atom(
            panel(
                a.at(x, 5, w - 1, 1),
                if i <= active { Chart1 } else { Muted },
            )
            .radius(Radius::Full),
        )
    }
    o
}
pub fn search_palette(a: Area, query: &str, pages: &[(&str, &str, &str)]) -> Organism {
    let mut o = Organism::new();
    o.atom(
        Atom::new(
            a,
            DialogProps {
                open: true,
                aria_label: "Find a page".into(),
                ..Default::default()
            },
        )
        .fill(Sidebar)
        .radius(Radius::Panel)
        .depth(Depth::Overlay),
    );
    o.atom(
        Atom::new(
            a.at(2, 2, a.w - 10, 6),
            InputProps {
                type_: "search".into(),
                value: query.into(),
                placeholder: "Find a page".into(),
                ..Default::default()
            },
        )
        .icon("search")
        .on("query"),
    );
    o.atom(
        button(a.at(a.w - 7, 2, 5, 6), "", "dismiss")
            .icon("x")
            .fill(Sidebar)
            .ink(Foreground),
    );
    let filtered = pages
        .iter()
        .copied()
        .filter(|p| p.0.to_lowercase().contains(&query.to_lowercase()))
        .take(((a.h - 12) / 6).max(0) as usize)
        .collect::<Vec<_>>();
    if filtered.is_empty() {
        o.atom(text(
            a.at(4, 11, a.w - 8, 4),
            "No matching pages",
            Face::Body,
        ))
    } else {
        o.molecule(menu(a.at(2, 10, a.w - 4, 30), &filtered, ""))
    }
    o
}
pub fn chart_panel(a: Area, title: &str, series: &[(&str, i32)], weekly: bool) -> Organism {
    let mut o = Organism::new();
    o.molecule(card(a, title));
    if a.w >= 55 {
        o.molecule(tabs(
            a.at(a.w - 23, 2, 20, 4),
            &[("Month", "month"), ("Week", "week")],
            usize::from(weekly),
        ))
    }
    let h = a.h - 14;
    for i in 0..=3 {
        o.atom(separator(a.at(3, 9 + h * i / 3, a.w - 6, 1)))
    }
    let count = series.len().max(1) as i32;
    let step = (a.w - 4) / count;
    let x0 = (a.w - step * count) / 2;
    for (i, (label, v)) in series.iter().enumerate() {
        let x = x0 + step * i as i32;
        let bh = (v.clamp(&0, &100) * h / 100).max(1);
        let w = (step * 2 / 3).max(1);
        let color = if i + 1 == series.len() {
            Chart2
        } else {
            Chart1
        };
        o.atom(panel(a.at(x + (step - w) / 2, 9 + h - bh, w, bh), color).radius(Radius::Small));
        o.atom(
            text(a.at(x, 10 + h, step, 3), *label, Face::Caption)
                .ink(MutedForeground)
                .align(Align::Center),
        );
    }
    o
}

/// A metric tile: a label, a preformatted value, an optional change and a caption.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stat {
    pub label: String,
    pub value: String,
    pub icon: String,
    pub delta: Option<StatDelta>,
    pub caption: String,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatDelta {
    pub label: String,
    pub trend: Trend,
    pub tone: Tone,
}
/// The metric card. Allocate at least 15 rows.
pub fn stat_card(a: Area, stat: &Stat) -> Organism {
    let mut o = Organism::new();
    let compact = a.w < 30;
    let m = if compact { 2 } else { 3 };
    let glyph = if stat.icon.is_empty() { 0 } else { 4 };
    o.molecule(card(a, ""));
    let face = if compact { Face::Label } else { Face::Body };
    let room = a.w - m * 2 - glyph;
    o.atom(
        text(
            a.at(m, 1, room, 4),
            fit(&stat.label, room * UNIT, face),
            face,
        )
        .ink(MutedForeground),
    );
    if glyph > 0 {
        o.atom(icon(a.at(a.w - m - 3, 1, 3, 4), &stat.icon).ink(MutedForeground));
    }
    let face = if compact || a.w < 30 {
        Face::Title
    } else {
        Face::Heading
    };
    o.atom(text(
        a.at(m, 5, a.w - m * 2, 5),
        fit(&stat.value, (a.w - m * 2) * UNIT, face),
        face,
    ));
    let mut x = m;
    if let Some(d) = &stat.delta {
        let w = pill_width(&d.label, 4).min(a.w - m * 2);
        o.molecule(delta(a.at(x, 11, w, 3), &d.label, d.trend, d.tone));
        x += w + 1;
    }
    if !stat.caption.is_empty() && a.w - x - m >= 6 {
        let room = a.w - x - m;
        o.atom(
            text(
                a.at(x, 11, room, 3),
                fit(&stat.caption, room * UNIT, Face::Caption),
                Face::Caption,
            )
            .ink(MutedForeground),
        );
    }
    o
}
/// A page title with a navigation trail (label, action ID) and actions (label, icon, action ID).
/// The last action is primary. Narrow headers show icon-only actions. Allocate 12 rows.
pub fn page_header(
    a: Area,
    title: &str,
    subtitle: &str,
    trail: &[(&str, &str)],
    actions: &[(&str, &str, &str)],
) -> Organism {
    let mut o = Organism::new();
    let compact = a.w * UNIT < COMPACT;
    let mut y = 0;
    if !trail.is_empty() {
        let mut x = 0;
        for (i, (label, id)) in trail.iter().enumerate() {
            let w = pill_width(label, 1);
            if x + w > a.w {
                break;
            }
            if i + 1 == trail.len() || id.is_empty() {
                o.atom(text(a.at(x, 0, w, 3), *label, Face::Label));
            } else {
                o.atom(
                    Atom::new(
                        a.at(x, 0, w, 3),
                        LinkProps {
                            href: format!("#{id}"),
                            ..Default::default()
                        },
                    )
                    .text(*label)
                    .face(Face::Label)
                    .ink(MutedForeground)
                    .on(id),
                );
            }
            x += w;
            if i + 1 < trail.len() && x + 3 <= a.w {
                o.atom(icon(a.at(x, 0, 2, 3), "chevron-right").ink(MutedForeground));
                x += 3;
            }
        }
        y = 4;
    }
    let mut x = a.w;
    for (i, (label, glyph, id)) in actions.iter().enumerate().rev() {
        let icon_only = compact && !glyph.is_empty();
        let w = if icon_only {
            5
        } else {
            (text_width(label, Face::Strong) + UNIT - 1) / UNIT
                + if glyph.is_empty() { 4 } else { 8 }
        };
        if x - w < a.w / 2 {
            break;
        }
        x -= w;
        let mut b = button(a.at(x, y, w, 5), if icon_only { "" } else { label }, id);
        if !glyph.is_empty() {
            b = b.icon(glyph);
        }
        if i + 1 != actions.len() {
            b = b.fill(Card).ink(CardForeground).border(Border);
        }
        o.atom(b);
        x -= 1;
    }
    let face = if compact { Face::Title } else { Face::Heading };
    let room = x - 1;
    o.atom(text(
        a.at(0, y, room, 5),
        fit(title, room * UNIT, face),
        face,
    ));
    if !subtitle.is_empty() {
        o.atom(
            text(
                a.at(0, y + 5, a.w, 3),
                fit(subtitle, a.w * UNIT, Face::Body),
                Face::Body,
            )
            .ink(MutedForeground),
        );
    }
    o
}
/// Rows a filter bar needs at a given width.
pub fn filter_bar_height(width: i32) -> i32 {
    if width >= 70 { 5 } else { 10 }
}
/// Page-wide search and active filter chips (label, action ID). The host owns the query text.
/// The input emits "{id}-query" and the reset button emits "{id}-clear".
pub fn filter_bar(
    a: Area,
    query: &str,
    placeholder: &str,
    chips: &[(&str, &str)],
    id: &str,
) -> Organism {
    let mut o = Organism::new();
    let wide = a.w >= 70;
    let iw = if wide { (a.w / 3).clamp(24, 40) } else { a.w };
    o.atom(
        Atom::new(
            a.at(0, 0, iw, 5),
            InputProps {
                type_: "search".into(),
                value: query.into(),
                placeholder: placeholder.into(),
                ..Default::default()
            },
        )
        .icon("search")
        .on(&format!("{id}-query")),
    );
    let (mut x, y) = if wide { (iw + 2, 1) } else { (0, 6) };
    let clear = if chips.is_empty() { 0 } else { 11 };
    for (i, (label, action)) in chips.iter().enumerate() {
        let w = pill_width(label, 6).min(24);
        let reserve = if i + 1 < chips.len() { 5 } else { 0 };
        if x + w + clear + reserve > a.w {
            if x + 4 + clear <= a.w {
                let rest = chips.len() - i;
                o.atom(
                    text(a.at(x, y, 4, 3), format!("+{rest}"), Face::Label).ink(MutedForeground),
                );
            }
            break;
        }
        o.molecule(chip(a.at(x, y, w, 3), label, action));
        x += w + 1;
    }
    if !chips.is_empty() {
        o.atom(
            button(
                a.at(a.w - 10, y, 10, 3),
                "Clear all",
                &format!("{id}-clear"),
            )
            .face(Face::Label)
            .fill(Background)
            .ink(MutedForeground),
        );
    }
    o
}

/// A passive overlay built from decorative separators at whole-unit boundaries.
pub fn grid(a: Area) -> Organism {
    let mut guides = Organism::new();
    for vertical in [true, false] {
        for i in 0..if vertical { a.w } else { a.h } {
            let area = if vertical {
                a.at(i, 0, 1, a.h)
            } else {
                a.at(0, i, a.w, 1)
            };
            let mut guide = Atom::new(
                area,
                SeparatorProps {
                    orientation: if vertical { "vertical" } else { "horizontal" }.into(),
                    decorative: true,
                },
            );
            guide.guide = true;
            guides.atom(guide);
        }
    }
    guides
}
