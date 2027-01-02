//! Evaluation: the approved rule set in force is evaluated against a pinned context and evidence manifest, and answers
//! Qualified, Unqualified, PendingEvidence or Conflict with its reasons.

use super::conflicts;
use super::registry::PrincipleRule;
use super::{Outcome, Qualification, Scope};

pub fn evaluate(scope: &Scope, rules: &[&PrincipleRule], required_roles: &[&str]) -> Outcome {
    if let Some(conflict) = conflicts::find(rules, &scope.cutoff) {
        return scope.answer(conflict);
    }
    if !rules.iter().any(|rule| rule.covers(&scope.cutoff)) {
        return scope.answer(Qualification::PendingConfiguration(vec![
            "a rule in force at the cutoff".into(),
        ]));
    }
    scope.qualify(required_roles)
}

#[cfg(test)]
mod tests {
    use super::super::registry::rule;
    use super::super::scope;
    use super::*;

    #[test]
    fn a_conflict_comes_before_evidence() {
        let (a, b) = (rule("a", 1), rule("b", 2));
        assert!(evaluate(&scope(&["invoice"]), &[&a, &b], &["invoice"]).proceeds());
        let clash = rule("c", 1);
        assert!(matches!(
            evaluate(&scope(&["invoice"]), &[&a, &clash], &["invoice"]).qualification,
            Qualification::Conflict(_)
        ));
        assert!(matches!(
            evaluate(&scope(&[]), &[&a], &["invoice"]).qualification,
            Qualification::PendingEvidence(_)
        ));
    }
}
