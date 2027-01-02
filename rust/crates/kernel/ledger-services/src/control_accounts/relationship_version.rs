//! Editions of a relationship over time. Two editions in use on the same day are refused; an edition once used by a report is kept.

use crate::control_accounts::relationship::Relationship;
use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationshipVersion {
    pub edition: u64,
    pub from: String,
    /// The last day it is in use; open when none.
    pub until: Option<String>,
    pub relationship: Relationship,
}

impl RelationshipVersion {
    pub fn in_use_on(&self, day: &str) -> bool {
        self.from.as_str() <= day && self.until.as_deref().is_none_or(|last| day <= last)
    }
}

pub fn no_overlap(versions: &[RelationshipVersion]) -> Result<(), ServiceError> {
    for (index, one) in versions.iter().enumerate() {
        for two in &versions[index + 1..] {
            let one_ends_first = one
                .until
                .as_deref()
                .is_some_and(|last| last < two.from.as_str());
            let two_ends_first = two
                .until
                .as_deref()
                .is_some_and(|last| last < one.from.as_str());
            if !one_ends_first && !two_ends_first {
                return Err(ServiceError::Refused(format!(
                    "editions {} and {} are both in use",
                    one.edition, two.edition
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control_accounts::reference::ControlRef;

    fn version(edition: u64, from: &str, until: Option<&str>) -> RelationshipVersion {
        RelationshipVersion {
            edition,
            from: from.into(),
            until: until.map(str::to_owned),
            relationship: Relationship {
                control: ControlRef::new("b", "1100").unwrap(),
                owner_role: "sales".into(),
                members: vec![],
            },
        }
    }

    #[test]
    fn overlapping_editions_are_refused_and_following_ones_are_not() {
        assert!(no_overlap(&[
            version(1, "2026-01-01", Some("2026-06-30")),
            version(2, "2026-07-01", None)
        ])
        .is_ok());
        assert!(no_overlap(&[
            version(1, "2026-01-01", None),
            version(2, "2026-07-01", None)
        ])
        .is_err());
    }
}
