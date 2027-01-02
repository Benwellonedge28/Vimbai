//! Leases: commencement, the right-of-use asset, the lease liability, modifications and settlement, all under one lease
//! identity. A signed lease without evidence it has commenced posts nothing.

pub mod disclosures;
pub mod lease_liability;
pub mod modifications;
pub mod recognition;
pub mod right_of_use_asset;

#[cfg(test)]
mod tests {
    use super::recognition::{commence, Commencement};
    use vimbai_common::Money;

    #[test]
    fn a_signed_lease_without_commencement_posts_nothing() {
        assert_eq!(commence(true, false, None), Commencement::NotYet);
        assert!(matches!(
            commence(true, true, Some(&Money::parse("500").unwrap())),
            Commencement::Intent { .. }
        ));
    }
}
