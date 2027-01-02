//! Evidence coverage: each decision names the evidence roles it needs, who owns each, and the revision. A reference to a
//! collection with nothing in it covers nothing.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub role: String,
    pub owner: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    pub role: String,
    pub owner: String,
    pub revision: String,
    pub entries: Vec<String>,
}

pub fn uncovered<'a>(requirements: &'a [Requirement], held: &[Collection]) -> Vec<&'a str> {
    requirements
        .iter()
        .filter(|requirement| {
            !held.iter().any(|collection| {
                collection.role == requirement.role
                    && collection.owner == requirement.owner
                    && !collection.entries.is_empty()
            })
        })
        .map(|requirement| requirement.role.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_collection_is_not_coverage() {
        let needed = vec![Requirement {
            role: "contract".into(),
            owner: "legal".into(),
        }];
        let empty = Collection {
            role: "contract".into(),
            owner: "legal".into(),
            revision: "r1".into(),
            entries: vec![],
        };
        assert_eq!(
            uncovered(&needed, std::slice::from_ref(&empty)),
            vec!["contract"]
        );
        let full = Collection {
            entries: vec!["doc-1".into()],
            ..empty
        };
        assert!(uncovered(&needed, &[full]).is_empty());
    }
}
