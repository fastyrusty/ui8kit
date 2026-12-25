use ui8kit::*;

#[test]
fn theme_mode_resolves_system_light_and_dark() {
    assert_eq!(ThemeMode::System.resolve(false), Mode::Light);
    assert_eq!(ThemeMode::System.resolve(true), Mode::Dark);
    assert_eq!(ThemeMode::Light.resolve(true), Mode::Light);
    assert_eq!(ThemeMode::Dark.resolve(false), Mode::Dark);

    assert_eq!(ThemeMode::System.next(), ThemeMode::Light);
    assert_eq!(ThemeMode::Light.next(), ThemeMode::Dark);
    assert_eq!(ThemeMode::Dark.next(), ThemeMode::System);

    let dark = Theme::resolve(Skin::Default, ThemeMode::System, true);
    let light = Theme::resolve(Skin::Default, ThemeMode::System, false);
    assert_eq!(dark.mode, Mode::Dark);
    assert_eq!(light.mode, Mode::Light);
    assert_ne!(dark.color(Role::Background), light.color(Role::Background));
}

#[test]
fn embedded_phosphor_icons_and_custom_registration() {
    let names = embedded_icon_names();
    assert!(names.len() >= 40, "expected curated Phosphor icon set");
    assert!(lookup_svg("cursor").is_some());
    assert!(lookup_svg("square").is_some());
    assert!(lookup_svg("text-t").is_some());
    assert!(lookup_svg("sun").is_some());
    assert!(lookup_svg("moon").is_some());

    let custom_svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><rect x="4" y="4" width="16" height="16"/></svg>"#;
    register_svg("host-custom-rect", custom_svg);
    assert_eq!(lookup_svg("host-custom-rect").as_deref(), Some(custom_svg));
}

#[test]
fn text_input_handles_utf8_selection_ime_and_clipboard() {
    let mut cb = MemoryClipboard::default();
    let mut input = TextInputState::new("Hello");
    input.insert_str(" world");
    assert_eq!(input.as_str(), "Hello world");

    input.select_all();
    assert!(input.copy_to(&mut cb));
    assert_eq!(cb.peek(), "Hello world");

    input.move_end(false);
    input.move_left(true);
    input.move_left(true);
    input.move_left(true);
    input.move_left(true);
    input.move_left(true);
    assert_eq!(input.selected_text(), "world");
    assert!(input.cut_to(&mut cb));
    assert_eq!(input.as_str(), "Hello ");
    assert_eq!(cb.peek(), "world");

    input.apply_ime(ImeEvent::Enabled);
    input.apply_ime(ImeEvent::Preedit {
        text: "UI8".into(),
        cursor: Some((0, 3)),
    });
    assert_eq!(input.display_text(), "Hello UI8");
    input.apply_ime(ImeEvent::Commit("UI8Kit".into()));
    assert_eq!(input.as_str(), "Hello UI8Kit");
    assert!(!input.ime.is_composing());

    cb.set_text("!").unwrap();
    assert!(input.paste_from(&mut cb));
    assert_eq!(input.as_str(), "Hello UI8Kit!");
}

#[test]
fn a11y_tree_tracks_focusable_controls() {
    let mut tree = A11yTree::new();
    tree.push(A11yNode {
        id: "tool.rect".into(),
        role: A11yRole::Button,
        label: "Rectangle".into(),
        value: None,
        bounds: Rect { x: 8, y: 8, w: 32, h: 32 },
        focused: true,
        disabled: false,
        invalid: false,
        checked: Some(true),
    });
    tree.push(A11yNode {
        id: "label.title".into(),
        role: A11yRole::StaticText,
        label: "Canvas".into(),
        value: None,
        bounds: Rect { x: 48, y: 8, w: 64, h: 24 },
        focused: false,
        disabled: false,
        invalid: false,
        checked: None,
    });
    assert_eq!(tree.focusable_ids(), vec!["tool.rect"]);
    assert_eq!(tree.focused().map(|n| n.id.as_str()), Some("tool.rect"));
}

#[test]
fn i18n_defaults_to_english_with_optional_locale_packs() {
    let mut catalog = I18nCatalog::new();
    assert_eq!(catalog.locale(), Locale::En);
    catalog.insert(Locale::En, "tool.rectangle", "Rectangle");
    catalog.insert(Locale::En, "tool.text", "Text");
    assert_eq!(catalog.t("tool.rectangle"), "Rectangle");
    assert_eq!(catalog.t("missing.key"), "missing.key");

    let count = catalog
        .load_json(Locale::Ru, r#"{"tool.rectangle":"Rect-RU"}"#)
        .unwrap();
    assert_eq!(count, 1);
    catalog.set_locale(Locale::Ru);
    assert_eq!(catalog.t("tool.rectangle"), "Rect-RU");
    // Missing keys fall back to English cleanly.
    assert_eq!(catalog.t("tool.text"), "Text");
}

#[cfg(feature = "iced")]
#[test]
fn headless_iced_capture_renders_light_and_dark_scenes_with_phosphor_icons() {
    let mut toolbar = Organism::new();
    toolbar.atom(icon(Area::new(1, 1, 5, 5), "cursor"));
    toolbar.atom(icon(Area::new(7, 1, 5, 5), "square"));
    toolbar.atom(icon(Area::new(13, 1, 5, 5), "text-t"));
    toolbar.atom(button(Area::new(20, 1, 12, 5), "Export", "export"));

    let mut screen = Screen::new();
    screen.organism(toolbar);
    screen.validate(640, 240).expect("screen layout valid");

    let light = Theme::resolve(Skin::Default, ThemeMode::Light, false);
    let dark = Theme::resolve(Skin::Default, ThemeMode::Dark, true);
    let light_scene = screen.scene(640, 240, light, &Interaction::default(), 0);
    let dark_scene = screen.scene(640, 240, dark, &Interaction::default(), 0);

    let light_rgb = ui8kit::iced_backend::capture(light_scene).expect("light capture");
    let dark_rgb = ui8kit::iced_backend::capture(dark_scene).expect("dark capture");
    assert_eq!(light_rgb.len(), 640 * 240 * 3);
    assert_eq!(dark_rgb.len(), 640 * 240 * 3);
    assert_ne!(light_rgb, dark_rgb, "light and dark renders must differ");
}
