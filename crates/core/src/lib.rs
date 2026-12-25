//! Portable UI8Kit primitives, token system, icon registry, clipboard, IME, a11y, and i18n.
//! The core has no dependency on an event loop.

pub mod a11y;
mod application;
pub mod clipboard;
pub mod components;
pub mod foundations;
pub mod i18n;
pub mod icons;
pub mod ime;
mod paint;
pub mod patterns;
mod tree;
mod utilities;

use std::collections::BTreeMap;

pub use a11y::*;
pub use application::*;
pub use clipboard::*;
pub use foundations::*;
pub use i18n::*;
pub use icons::*;
pub use ime::*;
pub use paint::*;
pub use tree::*;

#[derive(Debug, Clone, Default)]
pub struct SelectOptionItem {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

pub struct PropDoc {
    pub name: &'static str,
    pub field: &'static str,
    pub ty: &'static str,
    pub description: &'static str,
    pub required: bool,
    pub nullable: bool,
    pub options: &'static [&'static str],
}

pub struct PartDoc {
    pub family: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub children: bool,
    pub props: &'static [PropDoc],
}

include!(concat!(env!("OUT_DIR"), "/kit.rs"));

impl Part {
    pub fn doc(self) -> &'static PartDoc {
        &PARTS[self as usize]
    }
}

#[derive(Clone, Debug)]
pub struct Props {
    pub part: Part,
    values: BTreeMap<&'static str, String>,
    flags: BTreeMap<&'static str, bool>,
    pub options: Vec<SelectOptionItem>,
}

impl Props {
    fn new(part: Part) -> Self {
        Self {
            part,
            values: Default::default(),
            flags: Default::default(),
            options: vec![],
        }
    }

    pub fn get(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or("")
    }

    pub fn flag(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }

    pub fn validate(&self) -> Result<(), String> {
        for p in self.part.doc().props {
            let value = self.get(p.name);
            if (p.required && value.is_empty())
                || (!p.options.is_empty() && !value.is_empty() && !p.options.contains(&value))
            {
                return Err(format!("{}.{} is invalid", self.part.doc().name, p.name));
            }
        }
        Ok(())
    }
}

/// Composition rules are enforced by the Rust API.
///
/// ```compile_fail
/// use ui8kit_core::*;
/// Screen::new().atom(button(Area::new(0, 0, 8, 5), "Save", "save"));
/// ```
///
/// ```compile_fail
/// use ui8kit_core::*;
/// Molecule::new().molecule(Molecule::new());
/// ```
///
/// ```compile_fail
/// use ui8kit_core::*;
/// Template::new().atom(text(Area::new(0, 0, 8, 5), "Title", Face::Title));
/// ```
#[cfg(doctest)]
mod composition_rules {}
