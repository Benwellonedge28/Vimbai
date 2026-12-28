//! The register of languages, checked as a whole, and the one that comes with the program.

use std::collections::BTreeMap;

use crate::locales::inheritance::{chain, find_cycle};
use crate::locales::{CodePlacement, LocaleDefinition, LocaleId, NumberSymbols};
use crate::InternationalisationError;

/// The edition of the languages that come with the program. A new language or a corrected rule is a new edition.
pub const BUNDLED_EDITION: &str = "vimbai-locales-2026-12-28";

/// Languages by tag. Every language but one falls back to another that is held, none falls back to itself, and the one at the end of
/// every chain writes numbers, so every language can write one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocaleRegistry {
    edition: String,
    by_id: BTreeMap<LocaleId, LocaleDefinition>,
}

impl LocaleRegistry {
    pub fn build(
        edition: &str,
        definitions: Vec<LocaleDefinition>,
    ) -> Result<Self, InternationalisationError> {
        let mut by_id = BTreeMap::new();
        for one in definitions {
            let id = one.id.clone();
            if by_id.insert(id.clone(), one).is_some() {
                return Err(InternationalisationError::Definition(format!(
                    "the language {id} is written down twice"
                )));
            }
        }
        let roots: Vec<&LocaleId> = by_id
            .values()
            .filter(|one| one.parent.is_none())
            .map(|one| &one.id)
            .collect();
        if roots.len() != 1 && !by_id.is_empty() {
            return Err(InternationalisationError::Definition(format!(
                "every language must fall back to one first language, and {} have none",
                roots.len()
            )));
        }
        for one in by_id.values() {
            if let Some(parent) = &one.parent {
                if !by_id.contains_key(parent) {
                    return Err(InternationalisationError::Definition(format!(
                        "{} falls back to {parent}, which is not held",
                        one.id
                    )));
                }
            }
        }
        if let Some(cycle) = find_cycle(&by_id) {
            return Err(InternationalisationError::FallbackCycle(
                cycle.iter().map(ToString::to_string).collect(),
            ));
        }
        if let Some(root) = roots.first() {
            if by_id[*root].numbers.is_none() {
                return Err(InternationalisationError::Definition(format!(
                    "the first language {root} does not say how it writes numbers"
                )));
            }
        }
        Ok(Self {
            edition: edition.to_owned(),
            by_id,
        })
    }

    /// English, French, Portuguese and Spanish, with the regions whose numbers are written differently.
    pub fn bundled() -> Self {
        let symbols = |decimal, group, grouping, minimum, code| {
            NumberSymbols::new(decimal, group, grouping, minimum, code).expect("bundled symbols")
        };
        let id = |tag: &str| LocaleId::read(tag).expect("a bundled tag");
        let one = |tag: &str, name: &str, parent: Option<&str>, numbers: Option<NumberSymbols>| {
            LocaleDefinition {
                id: id(tag),
                own_name: name.to_owned(),
                parent: parent.map(id),
                numbers,
            }
        };
        const NARROW: char = '\u{202F}';
        const NBSP: char = '\u{00A0}';
        use CodePlacement::{After, Before};
        Self::build(
            BUNDLED_EDITION,
            vec![
                one(
                    "en",
                    "English",
                    None,
                    Some(symbols('.', ',', (3, 3), 1, Before)),
                ),
                one(
                    "en-IN",
                    "English (India)",
                    Some("en"),
                    Some(symbols('.', ',', (3, 2), 1, Before)),
                ),
                one(
                    "fr",
                    "Français",
                    Some("en"),
                    Some(symbols(',', NARROW, (3, 3), 1, After)),
                ),
                one(
                    "fr-CA",
                    "Français (Canada)",
                    Some("fr"),
                    Some(symbols(',', NBSP, (3, 3), 1, After)),
                ),
                one(
                    "pt",
                    "Português",
                    Some("en"),
                    Some(symbols(',', '.', (3, 3), 1, Before)),
                ),
                one(
                    "pt-PT",
                    "Português (Portugal)",
                    Some("pt"),
                    Some(symbols(',', NBSP, (3, 3), 2, After)),
                ),
                one(
                    "es",
                    "Español",
                    Some("en"),
                    Some(symbols(',', '.', (3, 3), 2, After)),
                ),
                one(
                    "es-MX",
                    "Español (México)",
                    Some("es"),
                    Some(symbols('.', ',', (3, 3), 1, Before)),
                ),
            ],
        )
        .expect("the bundled languages")
    }

    pub fn edition(&self) -> &str {
        &self.edition
    }

    pub fn locales(&self) -> impl Iterator<Item = &LocaleDefinition> {
        self.by_id.values()
    }

    /// The language with exactly this tag. A tag that is not held is an error; falling back is the caller's choice, made with
    /// [`crate::negotiation::negotiate`].
    pub fn get(&self, id: &LocaleId) -> Result<&LocaleDefinition, InternationalisationError> {
        self.by_id
            .get(id)
            .ok_or_else(|| InternationalisationError::UnknownLocale(id.to_string()))
    }

    /// The language and the ones it falls back to, nearest first, ending at the first language.
    pub fn fallbacks(
        &self,
        id: &LocaleId,
    ) -> Result<Vec<&LocaleDefinition>, InternationalisationError> {
        self.get(id)?;
        Ok(chain(&self.by_id, id)
            .into_iter()
            .map(|one| &self.by_id[one])
            .collect())
    }

    /// How the language writes numbers: its own way, or the way of the nearest language it falls back to.
    pub fn numbers(&self, id: &LocaleId) -> Result<&NumberSymbols, InternationalisationError> {
        self.fallbacks(id)?
            .into_iter()
            .find_map(|one| one.numbers.as_ref())
            .ok_or_else(|| {
                InternationalisationError::Definition(format!("{id} has no way of writing numbers"))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(text: &str) -> LocaleId {
        LocaleId::read(text).expect("a tag")
    }

    fn plain(tag_text: &str, parent: Option<&str>) -> LocaleDefinition {
        LocaleDefinition {
            id: tag(tag_text),
            own_name: tag_text.to_owned(),
            parent: parent.map(tag),
            numbers: parent.is_none().then(|| {
                NumberSymbols::new('.', ',', (3, 3), 1, CodePlacement::Before).expect("symbols")
            }),
        }
    }

    #[test]
    fn a_language_that_falls_back_to_itself_through_others_is_refused() {
        let looped = LocaleRegistry::build(
            "test",
            vec![
                plain("en", None),
                plain("fr", Some("es")),
                plain("es", Some("fr")),
            ],
        );
        assert!(
            matches!(looped, Err(InternationalisationError::FallbackCycle(_))),
            "{looped:?}"
        );
        let missing =
            LocaleRegistry::build("test", vec![plain("en", None), plain("fr", Some("de"))]);
        assert!(missing.is_err());
    }

    #[test]
    fn a_language_not_held_is_an_error_and_a_region_writes_numbers_its_own_way_or_its_parents() {
        let held = LocaleRegistry::bundled();
        assert!(matches!(
            held.get(&tag("de")),
            Err(InternationalisationError::UnknownLocale(_))
        ));
        assert_eq!(held.numbers(&tag("es-MX")).expect("symbols").decimal, '.');
        assert_eq!(held.numbers(&tag("es")).expect("symbols").decimal, ',');
        let chain: Vec<String> = held
            .fallbacks(&tag("pt-PT"))
            .expect("a chain")
            .iter()
            .map(|one| one.id.to_string())
            .collect();
        assert_eq!(chain, ["pt-PT", "pt", "en"]);
    }
}
