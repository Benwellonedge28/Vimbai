//! Authorising an export for one snapshot edition and the record kinds asked for. A decision made for an earlier edition
//! is history, not permission for this one.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportDecision {
    pub snapshot_edition: u32,
    pub categories: Vec<String>,
    pub allowed: bool,
}

pub fn authorised(decision: &ExportDecision, edition: u32, categories: &[&str]) -> bool {
    decision.allowed
        && decision.snapshot_edition == edition
        && categories
            .iter()
            .all(|wanted| decision.categories.iter().any(|one| one == wanted))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_earlier_decision_does_not_cover_a_new_edition() {
        let decision = ExportDecision {
            snapshot_edition: 2,
            categories: vec!["ledger".into()],
            allowed: true,
        };
        assert!(authorised(&decision, 2, &["ledger"]));
        assert!(!authorised(&decision, 3, &["ledger"]));
        assert!(!authorised(&decision, 2, &["payroll"]));
    }
}
