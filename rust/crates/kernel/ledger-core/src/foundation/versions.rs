//! The versions a record carries, each in its own field and compared only with its own kind: the schema it is written in, the edition
//! of the state it describes, and the edition of the policy it was decided under. A missing policy stays missing; it is never taken to
//! be the schema's or the state's number. The integrity formats the ledger verifies are listed here, and any other is refused.

use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemaVersion(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateEdition(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PolicyEdition(pub u32);

/// The three versions of one record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Versions {
    pub schema: SchemaVersion,
    pub state: StateEdition,
    pub policy: Option<PolicyEdition>,
}

impl Versions {
    /// `schema;state;policy`, with an empty policy when there is none.
    pub fn written(&self) -> String {
        format!(
            "{};{};{}",
            self.schema.0,
            self.state.0,
            self.policy.map(|one| one.0.to_string()).unwrap_or_default()
        )
    }

    pub fn read(text: &str) -> Result<Self, LedgerError> {
        let unreadable = || LedgerError::Unreadable {
            what: "versions",
            said: text.to_owned(),
        };
        let parts: Vec<&str> = text.split(';').collect();
        let [schema, state, policy] = parts.as_slice() else {
            return Err(unreadable());
        };
        Ok(Self {
            schema: SchemaVersion(schema.parse().map_err(|_| unreadable())?),
            state: StateEdition(state.parse().map_err(|_| unreadable())?),
            policy: match *policy {
                "" => None,
                said => Some(PolicyEdition(said.parse().map_err(|_| unreadable())?)),
            },
        })
    }
}

/// The version of the kernel's contracts this build keeps.
pub const CONTRACT_VERSION: SchemaVersion = SchemaVersion(1);

/// The integrity formats this build can verify, oldest first. New entries are written in the last.
pub const SUPPORTED_FORMATS: [FormatVersion; 3] = [
    FormatVersion::LegacyJsonFloat,
    FormatVersion::LegacyJsonExact,
    FormatVersion::One,
];

/// A contract version this build keeps, or a refusal: an unknown version is never read as the nearest one.
pub fn supported_contract(version: SchemaVersion) -> Result<SchemaVersion, LedgerError> {
    if version == CONTRACT_VERSION {
        Ok(version)
    } else {
        Err(LedgerError::UnsupportedVersion(version.0.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_policy_is_restored_missing_and_not_as_another_number() {
        let kept = Versions {
            schema: SchemaVersion(1),
            state: StateEdition(2),
            policy: None,
        };
        let back = Versions::read(&kept.written()).unwrap();
        assert_eq!(back, kept);
        assert_eq!(back.policy, None);
        assert!(Versions::read("1;2").is_err());
        assert!(Versions::read("1;x;").is_err());
    }

    #[test]
    fn an_unknown_contract_or_integrity_version_is_refused() {
        assert!(supported_contract(SchemaVersion(1)).is_ok());
        assert!(matches!(
            supported_contract(SchemaVersion(2)),
            Err(LedgerError::UnsupportedVersion(_))
        ));
        assert!(FormatVersion::read("2").is_err());
        assert_eq!(SUPPORTED_FORMATS.last(), Some(&FormatVersion::One));
    }
}
