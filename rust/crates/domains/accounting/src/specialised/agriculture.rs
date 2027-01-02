//! Agriculture: biological assets and the produce harvested from them, routed only under an approved framework edition
//! and with accepted operational evidence.

pub mod agricultural_produce;
pub mod biological_assets;

use super::{family, Family};

pub fn route(framework_decision: Option<&str>, harvest_evidence: bool) -> Family {
    family(true, framework_decision, harvest_evidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_harvest_without_a_decision_stays_unresolved() {
        assert!(matches!(route(None, true), Family::Pending(_)));
    }
}
