//! A reference to something another component owns: the owner, the stable id it issued, and the exact version. A label that prints
//! the same under two owners is two references, and an alias with no owner is resolved through its owner before it is used.

use crate::foundation::errors::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnedReference {
    pub owner: String,
    pub id: String,
    pub version: u64,
}

impl OwnedReference {
    pub fn new(owner: &str, id: &str, version: u64) -> Result<Self, ServiceError> {
        if owner.trim().is_empty() || id.trim().is_empty() {
            return Err(ServiceError::InvalidReference(format!("{owner}/{id}")));
        }
        Ok(Self {
            owner: owner.to_owned(),
            id: id.to_owned(),
            version,
        })
    }

    /// An alias resolved through the one owner that answers for it. An alias two owners answer for is refused as ambiguous.
    pub fn resolve(
        alias: &str,
        answers: &[OwnedReference],
    ) -> Result<OwnedReference, ServiceError> {
        let found: Vec<&OwnedReference> = answers.iter().filter(|one| one.id == alias).collect();
        match found.as_slice() {
            [one] => Ok((*one).clone()),
            [] => Err(ServiceError::InvalidReference(alias.to_owned())),
            many => Err(ServiceError::Refused(format!(
                "{alias} is kept by {} owners ({}); say which",
                many.len(),
                many.iter()
                    .map(|one| one.owner.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_label_under_two_owners_stays_two_references() {
        let a = OwnedReference::new("A", "X", 1).unwrap();
        let b = OwnedReference::new("B", "X", 1).unwrap();
        assert_ne!(a, b);
        let both = [a.clone(), b];
        assert!(
            OwnedReference::resolve("X", &both).is_err(),
            "an alias two owners answer for is not guessed"
        );
        assert_eq!(
            OwnedReference::resolve("X", std::slice::from_ref(&a)).unwrap(),
            a
        );
    }
}
