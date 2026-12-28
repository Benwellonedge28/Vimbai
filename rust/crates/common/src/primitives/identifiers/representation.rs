//! An identifier: a key, and where the key belongs.

use serde::{Deserialize, Serialize};

use super::{validate_key, Namespace};
use crate::errors::RepresentationError;

/// Two are equal only when kind, scope and key all are. The key is kept letter for letter and means nothing by itself.
///
/// The order is for sorting only. It says nothing about which thing came first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "Written")]
pub struct Identifier {
    namespace: Namespace,
    key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    namespace: Namespace,
    key: String,
}

impl TryFrom<Written> for Identifier {
    type Error = RepresentationError;

    fn try_from(written: Written) -> Result<Self, Self::Error> {
        Identifier::new(written.namespace, &written.key)
    }
}

impl Identifier {
    pub fn new(namespace: Namespace, key: &str) -> Result<Self, RepresentationError> {
        validate_key(key)?;
        Ok(Identifier {
            namespace,
            key: key.to_string(),
        })
    }

    pub fn namespace(&self) -> &Namespace {
        &self.namespace
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

#[cfg(test)]
mod tests {
    use super::super::{expect_namespace, LONGEST_KEY};
    use super::*;
    use crate::errors::CompatibilityError;
    use crate::foundation::Name;

    fn within(kind: &str, scope: &str) -> Namespace {
        Namespace::within(Name::new(kind).expect("a name"), scope).expect("a namespace")
    }

    #[test]
    fn the_same_key_in_another_book_or_of_another_kind_is_another_thing() {
        let one = Identifier::new(within("invoice", "book-1"), "7").expect("an id");
        for elsewhere in [within("invoice", "book-2"), within("bill", "book-1")] {
            assert_ne!(one, Identifier::new(elsewhere.clone(), "7").expect("an id"));
            assert_eq!(
                expect_namespace(&one, &elsewhere),
                Err(CompatibilityError::TypeMismatch)
            );
        }
        assert_eq!(expect_namespace(&one, &within("invoice", "book-1")), Ok(()));
    }

    #[test]
    fn a_key_is_kept_as_it_is_or_refused() {
        let namespace = within("invoice", "book-1");
        let of = |key: &str| Identifier::new(namespace.clone(), key);
        assert_eq!(of("INV 007-é").expect("an id").key(), "INV 007-é");
        assert!(of(&"x".repeat(LONGEST_KEY)).is_ok());
        for wrong in ["", " 7", "7 ", "7\n8", &"x".repeat(LONGEST_KEY + 1)] {
            assert_eq!(of(wrong), Err(RepresentationError::Malformed), "{wrong:?}");
        }
    }

    #[test]
    fn it_comes_back_from_a_file_and_is_checked_on_the_way() {
        let id = Identifier::new(within("invoice", "book-1"), "7").expect("an id");
        let text = r#"{"namespace":{"kind":"invoice","scope":"book-1"},"key":"7"}"#;
        assert_eq!(serde_json::to_string(&id).expect("written"), text);
        assert_eq!(serde_json::from_str::<Identifier>(text).expect("read"), id);
        for wrong in [
            text.replace("\"7\"", "\"\""),
            text.replace("\"book-1\"", "\" \""),
            text.replace("\"7\"", "7"),
        ] {
            assert!(
                serde_json::from_str::<Identifier>(&wrong).is_err(),
                "{wrong}"
            );
        }
    }
}
