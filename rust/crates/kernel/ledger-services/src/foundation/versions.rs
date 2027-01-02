//! The versions a result speaks to, each of its own kind: the schema it is written in, the policy it was decided under, the cut of
//! the journal it was read at, and the revision of the aggregate it reports. Two of different kinds are never compared or ordered.

use std::cmp::Ordering;

use vimbai_ledger_core::foundation::versions::{PolicyEdition, SchemaVersion, StateEdition};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Version {
    Schema(SchemaVersion),
    Policy(PolicyEdition),
    /// The journal's edition a read was made at.
    Cut(StateEdition),
    /// The revision of a derived aggregate, such as a kept balance.
    Aggregate(u64),
}

impl Version {
    /// An order only within one kind; none across kinds.
    pub fn compare(&self, other: &Version) -> Option<Ordering> {
        match (self, other) {
            (Self::Schema(a), Self::Schema(b)) => Some(a.cmp(b)),
            (Self::Policy(a), Self::Policy(b)) => Some(a.cmp(b)),
            (Self::Cut(a), Self::Cut(b)) => Some(a.cmp(b)),
            (Self::Aggregate(a), Self::Aggregate(b)) => Some(a.cmp(b)),
            _ => None,
        }
    }

    pub fn written(&self) -> String {
        match self {
            Self::Schema(v) => format!("schema:{}", v.0),
            Self::Policy(v) => format!("policy:{}", v.0),
            Self::Cut(v) => format!("cut:{}", v.0),
            Self::Aggregate(v) => format!("aggregate:{v}"),
        }
    }

    pub fn read(text: &str) -> Option<Self> {
        let (kind, number) = text.split_once(':')?;
        match kind {
            "schema" => number.parse().ok().map(|n| Self::Schema(SchemaVersion(n))),
            "policy" => number.parse().ok().map(|n| Self::Policy(PolicyEdition(n))),
            "cut" => number.parse().ok().map(|n| Self::Cut(StateEdition(n))),
            "aggregate" => number.parse().ok().map(Self::Aggregate),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_two_and_revision_two_are_separate_and_never_substitute() {
        let schema = Version::Schema(SchemaVersion(2));
        let revision = Version::Aggregate(2);
        assert_ne!(schema, revision);
        assert_eq!(
            schema.compare(&revision),
            None,
            "different kinds have no order"
        );
        assert_eq!(Version::read(&schema.written()), Some(schema));
        assert_eq!(Version::read(&revision.written()), Some(revision));
        assert_eq!(Version::read("2"), None);
    }
}
