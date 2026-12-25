# ui8kit

Native Rust UI8Kit primitives, desktop input foundations, and an Iced renderer.

Licensed under the **Apache-2.0** license.

## Architecture

- `crates/core` (`ui8kit-core`):
  - Token-driven UI8Kit primitives, 8+4 spacing grid, typography, skins, and `ThemeMode::{System, Light, Dark}`.
  - Embedded curated Phosphor Icons (MIT) rendered via `resvg`, plus runtime `register_svg` for host crates.
  - Desktop foundations: `Clipboard` + `MemoryClipboard`, `ImeState` + UTF-8 safe `TextInputState`, `A11yTree`, and `I18nCatalog` (English default, optional locale packs).
- `crates/iced` (`ui8kit-iced`):
  - Iced 0.14 renderer (`wgpu` GPU with `tiny-skia` CPU fallback and deterministic headless `capture`).
  - Cross-platform OS dark/light mode detection (`system_is_dark`) and system clipboard (`SystemClipboard` with headless fallback).

## Verification

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
