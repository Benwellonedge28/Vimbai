//! Searching by a part of the code or the name.

use crate::definition::CurrencyDefinition;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// Every currency whose code begins with `text` or whose name contains it, in the order of their identities, one at a time.
    /// The caller decides how many to take. Several may fit, and none of them is chosen.
    pub fn search<'a>(&'a self, text: &str) -> impl Iterator<Item = &'a CurrencyDefinition> + 'a {
        let wanted = text.trim().to_lowercase();
        self.definitions().iter().filter(move |one| {
            !wanted.is_empty()
                && (one.code.as_str().to_lowercase().starts_with(&wanted)
                    || one.name.to_lowercase().contains(&wanted))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::bundled;

    #[test]
    fn a_search_gives_all_that_fit_and_chooses_none() {
        let codes = |text: &str| -> Vec<String> {
            let found = bundled().search(text);
            found.map(|one| one.code.to_string()).collect()
        };
        assert_eq!(codes("zimbabwe").len(), 6);
        assert!(codes("dollar").len() > 10);
        assert_eq!(codes("kwd"), ["KWD"]);
        assert!(codes("  ").is_empty() && codes("no such money").is_empty());
    }
}
