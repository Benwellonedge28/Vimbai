//! Which components a deployment can actually run for a Book. Choosing a profile does not make its components exist:
//! each is accepted per instance and deployment, at a stated version, or it is not offered.

use super::Outcome;
use crate::foundation::book_type::{BookTypeId, Classification};

/// A component a deployment says it can run, and at which version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepted {
    pub component: String,
    pub version: u32,
}

pub trait ComponentProvider {
    fn accepted(&self, profile: BookTypeId, component: &str) -> Outcome<Accepted>;
}

/// The components a Book may use: those its deployment accepted for its profile, at least at `minimum`. An unresolved
/// older Book gets none until its profile is known.
pub fn usable<P: ComponentProvider + ?Sized>(
    provider: &P,
    classification: &Classification,
    wanted: &[(&str, u32)],
) -> Vec<Accepted> {
    let Some(profile) = classification.profile() else {
        return Vec::new();
    };
    wanted
        .iter()
        .filter_map(
            |(component, minimum)| match provider.accepted(profile, component) {
                Outcome::Qualified(accepted) if accepted.version >= *minimum => Some(accepted),
                _ => None,
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct OnlyInvoicesForTraders;
    impl ComponentProvider for OnlyInvoicesForTraders {
        fn accepted(&self, profile: BookTypeId, component: &str) -> Outcome<Accepted> {
            match (profile, component) {
                (BookTypeId::SoleTrader | BookTypeId::Company | BookTypeId::Hustle, "invoices") => {
                    Outcome::Qualified(Accepted {
                        component: "invoices".into(),
                        version: 2,
                    })
                }
                _ => Outcome::Unresolved("not deployed".into()),
            }
        }
    }

    #[test]
    fn each_profile_gets_only_what_its_deployment_accepted() {
        for profile in BookTypeId::ALL {
            let got = usable(
                &OnlyInvoicesForTraders,
                &Classification::Resolved {
                    profile,
                    edition: 1,
                },
                &[("invoices", 1), ("payroll", 1)],
            );
            let trader = matches!(
                profile,
                BookTypeId::SoleTrader | BookTypeId::Company | BookTypeId::Hustle
            );
            assert_eq!(got.len(), usize::from(trader), "{profile:?}");
        }
        let legacy = Classification::Unresolved {
            legacy_tier: Some("business".into()),
        };
        assert!(usable(&OnlyInvoicesForTraders, &legacy, &[("invoices", 1)]).is_empty());
    }
}
