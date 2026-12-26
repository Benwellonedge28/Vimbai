//! From a proposed version to the one in use.

use super::{compare_versions, Version, VersionNumber};
use crate::errors::{ArithmeticError, CommonError, CompatibilityError, ValidationError};

/// A version that has been proposed and is not in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate(pub Version);

/// The version in use. A version merely seen somewhere is a plain [`Version`], and does not become this by being newer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Active(Version);

impl Active {
    /// The first version of a thing.
    pub fn first(candidate: Candidate) -> Self {
        Active(candidate.0)
    }

    pub fn version(&self) -> &Version {
        &self.0
    }
}

/// The version after a counted one. The next dotted version or label is a decision, so it is not made here.
pub fn next_version(version: &Version) -> Result<Candidate, CommonError> {
    let VersionNumber::Counter(number) = version.number else {
        return Err(CompatibilityError::UnsupportedCapability.into());
    };
    let next = number.checked_add(1).ok_or(ArithmeticError::Overflow)?;
    Ok(Candidate(Version {
        of: version.of.clone(),
        number: VersionNumber::Counter(next),
    }))
}

/// Put a candidate in the place of the version in use. It has to be a later version of the same thing.
pub fn activate(active: &Active, candidate: Candidate) -> Result<Active, CommonError> {
    if compare_versions(&candidate.0, &active.0)?.is_gt() {
        Ok(Active(candidate.0))
    } else {
        Err(ValidationError::Conflict.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::Name;
    use crate::primitives::identifiers::{Identifier, Namespace};

    fn of(thing: &str, number: VersionNumber) -> Version {
        let kind = Name::new("rate_table").expect("a name");
        Version {
            of: Identifier::new(Namespace::everywhere(kind), thing).expect("an id"),
            number,
        }
    }

    fn dotted(text: &str) -> Version {
        of("vat", VersionNumber::dotted(text).expect("a version"))
    }

    #[test]
    fn one_point_ten_is_later_than_one_point_nine() {
        let active = Active::first(Candidate(dotted("1.9")));
        let newer = activate(&active, Candidate(dotted("1.10"))).expect("later");
        assert_eq!(newer.version(), &dotted("1.10"));
        for not_later in ["1.9", "1.8"] {
            assert_eq!(
                activate(&active, Candidate(dotted(not_later))),
                Err(ValidationError::Conflict.into())
            );
        }
    }

    #[test]
    fn versions_that_cannot_be_ordered_are_not_guessed_at() {
        let unordered = Err(CompatibilityError::UnsupportedCapability);
        assert_eq!(
            compare_versions(&dotted("1.2"), &dotted("1.2.0")),
            unordered
        );
        let label = |text| of("vat", VersionNumber::label(text).expect("a label"));
        assert_eq!(compare_versions(&label("a"), &label("b")), unordered);
        assert!(compare_versions(&label("a"), &label("a")).is_ok());
        let one = VersionNumber::Counter(1);
        assert_eq!(
            compare_versions(&of("vat", one.clone()), &of("paye", one)),
            Err(CompatibilityError::TypeMismatch)
        );
    }

    #[test]
    fn a_counter_stops_at_its_end() {
        let counted = |number| of("vat", VersionNumber::Counter(number));
        assert_eq!(next_version(&counted(1)), Ok(Candidate(counted(2))));
        assert_eq!(
            next_version(&counted(u64::MAX)),
            Err(ArithmeticError::Overflow.into())
        );
        assert!(next_version(&dotted("1.2")).is_err());
    }
}
