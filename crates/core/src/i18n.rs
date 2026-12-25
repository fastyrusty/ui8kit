//! Minimal i18n catalog. English is always the default; optional localization
//! packs (such as Russian in user Settings) can be loaded at runtime.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Locale {
    #[default]
    En,
    Ru,
}

impl Locale {
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Self::En),
            "ru" | "ru-ru" => Some(Self::Ru),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct I18nCatalog {
    locale: Locale,
    strings: BTreeMap<Locale, BTreeMap<String, String>>,
}

impl I18nCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn locale(&self) -> Locale {
        self.locale
    }

    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    pub fn insert(&mut self, locale: Locale, key: impl Into<String>, value: impl Into<String>) {
        self.strings
            .entry(locale)
            .or_default()
            .insert(key.into(), value.into());
    }

    /// Load a flat JSON object (`{"key": "value"}`) for a locale pack.
    pub fn load_json(&mut self, locale: Locale, json_str: &str) -> Result<usize, String> {
        let map: BTreeMap<String, String> =
            serde_json::from_str(json_str).map_err(|e| format!("invalid locale json: {e}"))?;
        let count = map.len();
        self.strings.entry(locale).or_default().extend(map);
        Ok(count)
    }

    /// Resolve a key in the active locale, falling back to English and then the key itself.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(val) = self.strings.get(&self.locale).and_then(|m| m.get(key)) {
            return val.as_str();
        }
        if let Some(val) = self.strings.get(&Locale::En).and_then(|m| m.get(key)) {
            return val.as_str();
        }
        key
    }
}
