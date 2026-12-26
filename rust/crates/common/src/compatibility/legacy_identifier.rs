//! Older names for things that have an identifier now.

use std::collections::BTreeMap;

use crate::errors::ValidationError;
use crate::primitives::identifiers::Identifier;

/// A list of older names and what each stands for, put together by somebody who knows. Nothing is guessed from likeness.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aliases(BTreeMap<String, Identifier>);

impl Aliases {
    /// One old name for two things is refused, because either choice would mix up their records.
    pub fn new(
        known: impl IntoIterator<Item = (String, Identifier)>,
    ) -> Result<Self, ValidationError> {
        let mut aliases = BTreeMap::new();
        for (old, id) in known {
            if aliases.get(&old).is_some_and(|other| *other != id) {
                return Err(ValidationError::Ambiguous);
            }
            aliases.insert(old, id);
        }
        Ok(Aliases(aliases))
    }

    /// What the old name stands for. One that is not in the list is an error, not a new thing.
    pub fn resolve(&self, old: &str) -> Result<&Identifier, ValidationError> {
        self.0.get(old).ok_or(ValidationError::Missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::Name;
    use crate::primitives::identifiers::Namespace;

    #[test]
    fn an_old_name_stands_for_one_thing_or_is_refused() {
        let id = |key: &str| {
            let namespace = Namespace::everywhere(Name::new("account").expect("a name"));
            Identifier::new(namespace, key).expect("an id")
        };
        let old = |name: &str, key: &str| (name.to_string(), id(key));
        let aliases = Aliases::new([old("Cash", "1"), old("cash", "2"), old("Till", "1")]);
        let aliases = aliases.expect("clear");
        assert_eq!(aliases.resolve("Cash"), Ok(&id("1")));
        assert_eq!(aliases.resolve("cash"), Ok(&id("2")));
        assert_eq!(aliases.resolve("CASH"), Err(ValidationError::Missing));
        assert!(Aliases::new([old("Cash", "1"), old("Cash", "1")]).is_ok());
        assert_eq!(
            Aliases::new([old("Cash", "1"), old("Cash", "2")]),
            Err(ValidationError::Ambiguous)
        );
    }
}
