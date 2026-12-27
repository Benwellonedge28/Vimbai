//! Searching by a part of the code or the name.

use crate::definition::CurrencyDefinition;
use crate::registry::CurrencyRegistry;

impl CurrencyRegistry {
    /// Every currency whose code begins with `text`, or one of whose names contains it: the name of record, one in another language,
    /// another name people use, or that of its digital form. In the order of their identities, one at a time.
    /// The caller decides how many to take. Several may fit, and none of them is chosen.
    pub fn search<'a>(&'a self, text: &str) -> impl Iterator<Item = &'a CurrencyDefinition> + 'a {
        let wanted = text.trim().to_lowercase();
        self.definitions().iter().filter(move |one| {
            !wanted.is_empty()
                && (one.code.as_str().to_lowercase().starts_with(&wanted)
                    || self
                        .names_of(one)
                        .any(|name| name.to_lowercase().contains(&wanted)))
        })
    }

    /// Every name on record, the name of record first. Some may be told twice.
    pub fn names_of<'a>(
        &'a self,
        one: &'a CurrencyDefinition,
    ) -> impl Iterator<Item = &'a str> + 'a {
        let id = one.currency();
        let others = self.alternative_names().iter();
        let localised = self.localised_names().iter();
        std::iter::once(one.name.as_str())
            .chain(
                others
                    .filter(move |name| name.currency == *id)
                    .map(|name| name.name.as_str()),
            )
            .chain(self.digital_forms_of(id).map(|form| form.name.as_str()))
            .chain(
                localised
                    .filter(move |name| name.currency == *id)
                    .flat_map(|name| [name.one.as_str(), name.many.as_str()]),
            )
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
        assert_eq!(codes("renminbi"), ["CNY"]);
        assert_eq!(codes("livre sterling"), ["GBP"]);
        assert!(codes("  ").is_empty() && codes("no such money").is_empty());
    }
}
