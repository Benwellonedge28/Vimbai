//! The rounding policy an amount was rounded under, by name, edition and the scope it applies to. An amount rounded under an earlier
//! edition is read by that edition, never by whatever is in force now.

use crate::currency::rounding_constraints::RoundingPolicy;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundingPolicyRef {
    pub name: String,
    pub edition: u32,
    pub scope: String,
    pub rule: RoundingPolicy,
}

/// The edition named, from the editions kept; never the latest in its place.
pub fn edition_of<'a>(
    kept: &'a [RoundingPolicyRef],
    name: &str,
    edition: u32,
) -> Option<&'a RoundingPolicyRef> {
    kept.iter()
        .find(|one| one.name == name && one.edition == edition)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::rounding_constraints::Mode;

    #[test]
    fn an_amount_rounded_under_edition_one_is_read_by_edition_one() {
        let at = |edition, places| RoundingPolicyRef {
            name: "cash".into(),
            edition,
            scope: "b".into(),
            rule: RoundingPolicy {
                places,
                mode: Mode::HalfUp,
            },
        };
        let kept = [at(1, 2), at(2, 1)];
        assert_eq!(edition_of(&kept, "cash", 1).unwrap().rule.places, 2);
        assert_eq!(edition_of(&kept, "cash", 3), None);
    }
}
