//! Curated embedded Phosphor SVG icons plus runtime registration for host crates.

use crate::ICONS;
use std::collections::BTreeMap;
use std::sync::{OnceLock, RwLock};

fn custom_registry() -> &'static RwLock<BTreeMap<String, String>> {
    static REGISTRY: OnceLock<RwLock<BTreeMap<String, String>>> = OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(BTreeMap::new()))
}

/// Register a custom SVG icon at runtime (for host crates such as vellum or layouter).
/// Custom icons override embedded icons of the same name.
pub fn register_svg(name: impl Into<String>, svg: impl Into<String>) {
    if let Ok(mut map) = custom_registry().write() {
        map.insert(name.into(), svg.into());
    }
}

/// Look up an SVG icon by name, checking host-registered icons first and then
/// the embedded Phosphor icon set.
pub fn lookup_svg(name: &str) -> Option<String> {
    if let Ok(map) = custom_registry().read()
        && let Some(svg) = map.get(name)
    {
        return Some(svg.clone());
    }
    ICONS
        .iter()
        .find(|(k, _)| *k == name)
        .map(|(_, svg)| (*svg).to_string())
}

/// Return all embedded icon names in sorted order.
pub fn embedded_icon_names() -> Vec<&'static str> {
    ICONS.iter().map(|(k, _)| *k).collect()
}
