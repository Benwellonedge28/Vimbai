//! Whether a plan includes a feature, asked of the commercial owner. When plans cannot be reached, history a person is
//! already allowed to see stays readable: a missing plan answer limits new features, never old records.

use super::Outcome;
use crate::foundation::book_type::BookTypeId;

pub trait EntitlementProvider {
    fn entitled(&self, profile: BookTypeId, feature: &str) -> Outcome<bool>;
}

/// Whether a new feature may be offered: only on a qualified yes.
pub fn may_offer<P: EntitlementProvider + ?Sized>(
    provider: &P,
    profile: BookTypeId,
    feature: &str,
) -> bool {
    provider.entitled(profile, feature).qualified() == Some(&true)
}

/// Whether authorised history may be read. Entitlements never take it away.
pub fn may_read_history(authorised: bool, _plans: &Outcome<bool>) -> bool {
    authorised
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Offline;
    impl EntitlementProvider for Offline {
        fn entitled(&self, _: BookTypeId, _: &str) -> Outcome<bool> {
            Outcome::Unavailable("plans offline".into())
        }
    }

    #[test]
    fn offline_plans_hold_back_new_features_but_not_history() {
        for profile in BookTypeId::ALL {
            assert!(!may_offer(&Offline, profile, "forecasting"));
            assert!(may_read_history(
                true,
                &Offline.entitled(profile, "forecasting")
            ));
        }
    }
}
