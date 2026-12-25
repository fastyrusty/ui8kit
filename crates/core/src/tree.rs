use crate::*;

/// The only leaf in a composition. The rectangle is always in whole grid units.
#[derive(Clone, Debug)]
pub struct Atom {
    pub area: Area,
    pub props: Props,
    pub content: String,
    pub symbol: String,
    pub action: String,
    pub state: State,
    pub face: Face,
    pub align: Align,
    pub ink: Option<Role>,
    pub fill: Option<Role>,
    pub border: Option<Role>,
    pub radius: Radius,
    pub depth: Depth,
    pub image: Option<Bitmap>,
    pub(crate) guide: bool,
}
impl Atom {
    pub fn new(area: Area, props: impl Into<Props>) -> Self {
        Self {
            area,
            props: props.into(),
            content: String::new(),
            symbol: String::new(),
            action: String::new(),
            state: State::Default,
            face: Face::Body,
            align: Align::Left,
            ink: None,
            fill: None,
            border: None,
            radius: Radius::Control,
            depth: Depth::Flat,
            image: None,
            guide: false,
        }
    }
    pub fn text(mut self, t: impl Into<String>) -> Self {
        self.content = t.into();
        self
    }
    pub fn icon(mut self, t: &str) -> Self {
        self.symbol = t.into();
        self
    }
    pub fn on(mut self, id: &str) -> Self {
        self.action = id.into();
        self
    }
    pub fn state(mut self, v: State) -> Self {
        self.state = v;
        self
    }
    pub fn face(mut self, v: Face) -> Self {
        self.face = v;
        self
    }
    pub fn align(mut self, v: Align) -> Self {
        self.align = v;
        self
    }
    pub fn ink(mut self, v: Role) -> Self {
        self.ink = Some(v);
        self
    }
    pub fn fill(mut self, v: Role) -> Self {
        self.fill = Some(v);
        self
    }
    pub fn border(mut self, v: Role) -> Self {
        self.border = Some(v);
        self
    }
    pub fn radius(mut self, v: Radius) -> Self {
        self.radius = v;
        self
    }
    pub fn depth(mut self, v: Depth) -> Self {
        self.depth = v;
        self
    }
    pub fn bitmap(mut self, v: Bitmap) -> Self {
        self.image = Some(v);
        self
    }
    pub fn disabled(&self) -> bool {
        self.props.flag("Disabled") || self.state == State::Disabled
    }
}
pub fn panel(a: Area, role: Role) -> Atom {
    Atom::new(a, BoxProps::default()).fill(role)
}
pub fn text(a: Area, value: impl Into<String>, face: Face) -> Atom {
    Atom::new(a, TextProps::default()).text(value).face(face)
}
pub fn icon(a: Area, name: &str) -> Atom {
    Atom::new(
        a,
        IconProps {
            size: "md".into(),
            label: name.into(),
        },
    )
    .icon(name)
}
pub fn button(a: Area, label: &str, id: &str) -> Atom {
    Atom::new(
        a,
        ButtonProps {
            type_: "button".into(),
            ..Default::default()
        },
    )
    .text(label)
    .align(Align::Center)
    .face(Face::Strong)
    .on(id)
}
pub fn separator(a: Area) -> Atom {
    Atom::new(a, SeparatorProps::default())
}

// Flatten only at typed insertion points. No arbitrary child or paint escape hatch.
macro_rules! layer {
    ($name:ident, $($method:ident : $child:ident),*) => {
        #[derive(Default, Debug, Clone)]
        pub struct $name {
            leaves: Vec<Atom>,
        }

        impl $name {
            pub fn new() -> Self { Self::default() }
            pub fn atoms(&self) -> &[Atom] { &self.leaves }
            $(
                pub fn $method(&mut self, child: $child) {
                    self.leaves.extend(child.leaves);
                }
            )*
        }
    };
}
layer!(Molecule,);
layer!(Organism, molecule: Molecule);
layer!(Template, organism: Organism);
layer!(Screen, template: Template, organism: Organism);
impl Molecule {
    pub fn atom(&mut self, a: Atom) {
        self.leaves.push(a)
    }
}
impl Organism {
    pub fn atom(&mut self, a: Atom) {
        self.leaves.push(a)
    }
}
impl Screen {
    /// Replace a named slot, preserving the parent's grid allocation.
    pub fn insert(&mut self, name: &str, mut replacement: Atom) -> bool {
        if let Some(slot) = self
            .leaves
            .iter_mut()
            .find(|a| a.props.part == Part::Slot && a.props.get("Name") == name)
        {
            replacement.area = slot.area;
            *slot = replacement;
            true
        } else {
            false
        }
    }
    pub fn validate(&self, width: i32, height: i32) -> Result<(), String> {
        for atom in &self.leaves {
            atom.props.validate()?;
            let r = atom.area.pixels();
            if r.x < 0 || r.y < 0 || r.w <= 0 || r.h <= 0 || r.x + r.w > width || r.y + r.h > height
            {
                return Err(format!(
                    "Outside {width} × {height}: {:?} {:?} {r:?}",
                    atom.props.part, atom.content
                ));
            }
            if !atom.symbol.is_empty() && crate::icons::lookup_svg(&atom.symbol).is_none() {
                return Err(format!("Unknown icon {}", atom.symbol));
            }
        }
        Ok(())
    }
}
