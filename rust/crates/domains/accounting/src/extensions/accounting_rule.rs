//! An accounting rule provider: its input is checked for scope and for the evidence its schema requires. A provider
//! that returns no decision grants nothing; recognition stays with Accounting.

use super::ProviderAnswer;

#[derive(Debug, PartialEq, Eq)]
pub enum RuleResult {
    Decision(String),
    NoDecision,
}

pub fn check_input(
    scope: &str,
    allowed_scopes: &[&str],
    evidence: &[&str],
    required: &[&str],
) -> Result<(), String> {
    if !allowed_scopes
        .iter()
        .any(|allowed| scope.starts_with(allowed))
    {
        return Err(format!("The rule provider may not decide for {scope}."));
    }
    let missing: Vec<&str> = required
        .iter()
        .filter(|kind| !evidence.contains(kind))
        .copied()
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("The rule needs {}.", missing.join(", ")))
    }
}

/// What Accounting takes from a rule's answer: a recognised treatment only when the provider qualified one.
pub fn recognised(answer: &ProviderAnswer<String>) -> RuleResult {
    match &answer.qualified {
        Some(treatment) if answer.unresolved.is_empty() => RuleResult::Decision(treatment.clone()),
        _ => RuleResult::NoDecision,
    }
}

#[cfg(test)]
mod tests {
    use super::super::ProviderRef;
    use super::*;

    #[test]
    fn no_decision_grants_nothing() {
        assert!(check_input("book-b", &["book-b"], &["invoice"], &["invoice"]).is_ok());
        assert!(check_input("book-c", &["book-b"], &["invoice"], &[]).is_err());
        let from = ProviderRef {
            provider: "p".into(),
            revision: "r".into(),
            purpose: "rule".into(),
        };
        assert_eq!(
            recognised(&ProviderAnswer {
                from: from.clone(),
                qualified: None,
                unresolved: vec![]
            }),
            RuleResult::NoDecision
        );
        assert_eq!(
            recognised(&ProviderAnswer {
                from: from.clone(),
                qualified: Some("t".into()),
                unresolved: vec!["x".into()]
            }),
            RuleResult::NoDecision
        );
        assert_eq!(
            recognised(&ProviderAnswer {
                from,
                qualified: Some("t".into()),
                unresolved: vec![]
            }),
            RuleResult::Decision("t".into())
        );
    }
}
