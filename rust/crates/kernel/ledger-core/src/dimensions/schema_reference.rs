//! The schema a Book's dimensions follow, pinned by name and edition: each key with the values it allows, whether a posting must carry
//! it, and the rules across keys. A line is checked against the schema it names and no other.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRule {
    pub members: BTreeSet<String>,
    pub required: bool,
}

/// When `key` has `value`, `then_key` must have one of `allowed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Combination {
    pub key: String,
    pub value: String,
    pub then_key: String,
    pub allowed: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DimensionSchema {
    pub name: String,
    pub edition: u32,
    pub keys: BTreeMap<String, KeyRule>,
    pub combinations: Vec<Combination>,
    /// The fewest and most keys a line may carry; `None` for no upper bound.
    pub least: usize,
    pub most: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SchemaRef {
    pub name: String,
    pub edition: u32,
}

impl DimensionSchema {
    pub fn reference(&self) -> SchemaRef {
        SchemaRef {
            name: self.name.clone(),
            edition: self.edition,
        }
    }
}

#[cfg(test)]
pub(crate) mod fixture {
    use super::*;

    pub fn schema() -> DimensionSchema {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        DimensionSchema {
            name: "company".into(),
            edition: 2,
            keys: BTreeMap::from([
                (
                    "department".to_owned(),
                    KeyRule {
                        members: set(&["sales", "admin"]),
                        required: true,
                    },
                ),
                (
                    "region".to_owned(),
                    KeyRule {
                        members: set(&["north", "south"]),
                        required: false,
                    },
                ),
            ]),
            combinations: vec![Combination {
                key: "department".into(),
                value: "sales".into(),
                then_key: "region".into(),
                allowed: set(&["north"]),
            }],
            least: 1,
            most: Some(2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_schema_is_referred_to_by_its_name_and_edition_together() {
        let schema = fixture::schema();
        assert_eq!(
            schema.reference(),
            SchemaRef {
                name: "company".into(),
                edition: 2
            }
        );
        assert_ne!(
            schema.reference(),
            SchemaRef {
                name: "company".into(),
                edition: 1
            }
        );
    }
}
