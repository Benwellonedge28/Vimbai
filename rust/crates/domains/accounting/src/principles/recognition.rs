//! Recognition: which family (asset, liability, equity, revenue, expense, derecognition) a qualified fact is recognised
//! under, chosen from the approved applicability result. With no rule for it, the answer is a request for
//! configuration, never a default guess. Replaying the same recognition returns the original result; the same identity
//! with a different amount is a conflict, never a second charge.

pub mod assets;
pub mod derecognition;
pub mod equity;
pub mod expenses;
pub mod liabilities;
pub mod probability;
pub mod revenue;

use std::collections::BTreeMap;

use vimbai_common::Money;

use super::Qualification;

pub fn family(applicable: Option<&str>) -> Result<&str, Qualification> {
    match applicable {
        Some(
            family @ ("asset" | "liability" | "equity" | "revenue" | "expense" | "derecognition"),
        ) => Ok(family),
        Some(other) => Err(Qualification::PendingConfiguration(vec![format!(
            "a recognition rule for {other}"
        )])),
        None => Err(Qualification::PendingConfiguration(vec![
            "an applicable recognition rule".into(),
        ])),
    }
}

/// Recognised effects by (scope, fact revision, effect identity).
#[derive(Default)]
pub struct Recognised(BTreeMap<(String, String, String), Money>);

impl Recognised {
    pub fn record(
        &mut self,
        scope: &str,
        revision: &str,
        effect: &str,
        amount: Money,
    ) -> Result<Money, Qualification> {
        let key = (scope.to_owned(), revision.to_owned(), effect.to_owned());
        match self.0.get(&key) {
            Some(held) if held == &amount => Ok(held.clone()),
            Some(held) => Err(Qualification::Conflict(vec![format!(
                "{effect} was recognised at {}, not {}",
                held.to_every_place(),
                amount.to_every_place()
            )])),
            None => {
                self.0.insert(key, amount.clone());
                Ok(amount)
            }
        }
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replay_returns_the_original_and_a_different_amount_conflicts() {
        let mut recognised = Recognised::default();
        recognised
            .record("book-b", "f1@1", "wage", Money::parse("300").unwrap())
            .unwrap();
        assert_eq!(
            recognised
                .record("book-b", "f1@1", "wage", Money::parse("300").unwrap())
                .unwrap(),
            Money::parse("300").unwrap()
        );
        assert!(matches!(
            recognised.record("book-b", "f1@1", "wage", Money::parse("350").unwrap()),
            Err(Qualification::Conflict(_))
        ));
        assert_eq!(recognised.count(), 1);
        assert!(family(None).is_err());
        assert_eq!(family(Some("revenue")).unwrap(), "revenue");
    }
}
