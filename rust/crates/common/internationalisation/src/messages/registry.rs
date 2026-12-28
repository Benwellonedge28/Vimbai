//! Messages by identity and language.

use std::collections::BTreeMap;

use crate::locales::{LocaleId, LocaleRegistry};
use crate::messages::pattern::same_places;
use crate::InternationalisationError;

/// The words of each message in each language held. Every message is written in the first language, and a translation must have
/// the same places as it, so no language can drop or invent a value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageCatalogue {
    patterns: BTreeMap<String, BTreeMap<LocaleId, String>>,
}

impl MessageCatalogue {
    pub fn build(
        registry: &LocaleRegistry,
        rows: &[(&str, &str, &str)],
    ) -> Result<Self, InternationalisationError> {
        let root = registry
            .locales()
            .find(|one| one.parent.is_none())
            .map(|one| one.id.clone())
            .ok_or_else(|| {
                InternationalisationError::Definition("no first language is held".to_owned())
            })?;
        let mut patterns: BTreeMap<String, BTreeMap<LocaleId, String>> = BTreeMap::new();
        for (id, tag, pattern) in rows {
            let locale = LocaleId::read(tag)?;
            registry.get(&locale)?;
            crate::messages::placeholders(pattern)?;
            if patterns
                .entry((*id).to_owned())
                .or_default()
                .insert(locale.clone(), (*pattern).to_owned())
                .is_some()
            {
                return Err(InternationalisationError::Definition(format!(
                    "{id} is written twice in {locale}"
                )));
            }
        }
        for (id, by_locale) in &patterns {
            let first = by_locale.get(&root).ok_or_else(|| {
                InternationalisationError::Definition(format!("{id} is not written in {root}"))
            })?;
            for (locale, pattern) in by_locale {
                if !same_places(first, pattern)? {
                    return Err(InternationalisationError::Definition(format!(
                        "{id} in {locale} does not have the same places as in {root}"
                    )));
                }
            }
        }
        Ok(Self { patterns })
    }

    pub(crate) fn pattern(&self, id: &str, locale: &LocaleId) -> Option<&str> {
        self.patterns.get(id)?.get(locale).map(String::as_str)
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.patterns.keys().map(String::as_str)
    }
}
