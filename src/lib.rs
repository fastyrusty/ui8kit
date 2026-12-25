//! Native Rust UI8Kit primitives, desktop input foundations, and Iced renderer.

pub use ui8kit_core::*;

#[cfg(feature = "iced")]
pub use ui8kit_iced as iced_backend;

pub use ui8kit_iced::{load_fonts_from_dir, register_font_bytes};
