//! Ways of finding a row's partner, tried in order: its id, its reference, its exact amount on the dates allowed. When a way finds
//! more than one partner the row is a tie for a person, and no later way is tried.

pub mod ambiguity;
pub mod candidate;
pub mod date_constraints;
pub mod exact_amount_match;
pub mod identity_match;
pub mod reference_match;
pub mod unmatched;

use crate::reconciliation::evidence::MatchEvidence;
use crate::reconciliation::result::ReconciliationOutcome;
use crate::reconciliation::tolerance_policy::TolerancePolicy;
use candidate::Row;

/// Match every left row against the right rows. A right row is used at most once.
pub fn reconcile(
    left: &[Row],
    right: &[Row],
    policy: &TolerancePolicy,
    range_read_whole: bool,
) -> ReconciliationOutcome {
    let mut outcome = ReconciliationOutcome::default();
    let mut used: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for row in left {
        let open: Vec<&Row> = right
            .iter()
            .filter(|other| !used.contains(other.id.as_str()))
            .collect();
        let tries: [(&'static str, Vec<&Row>); 3] = [
            ("identity", identity_match::candidates(row, &open)),
            ("reference", reference_match::candidates(row, &open)),
            (
                "amount and date",
                exact_amount_match::candidates(row, &open, policy),
            ),
        ];
        let mut placed = false;
        for (rule, found) in tries {
            match found.as_slice() {
                [] => continue,
                [one] => {
                    used.insert(one.id.as_str());
                    outcome.matched.push(MatchEvidence::of(
                        row,
                        one,
                        vec!["currency", "amount"],
                        rule,
                    ));
                }
                many => outcome
                    .ambiguous
                    .push(ambiguity::Ambiguity::of(row, many, rule)),
            }
            placed = true;
            break;
        }
        if !placed {
            unmatched::place(&mut outcome, &row.id, range_read_whole);
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    fn row(id: &str, reference: &str, amount: &str) -> Row {
        Row {
            id: id.into(),
            source_id: None,
            edition: 1,
            day: "2026-03-02".into(),
            currency: "USD".into(),
            amount: Money::parse(amount).unwrap(),
            reference: reference.into(),
        }
    }

    #[test]
    fn two_rows_with_the_same_reference_and_amount_are_a_tie_for_a_person() {
        let outcome = reconcile(
            &[row("book-1", "R7", "20")],
            &[row("bank-1", "R7", "20"), row("bank-2", "R7", "20")],
            &TolerancePolicy::default(),
            true,
        );
        assert!(outcome.matched.is_empty());
        assert_eq!(
            outcome.ambiguous[0].candidates,
            vec!["bank-1".to_owned(), "bank-2".to_owned()]
        );
    }

    #[test]
    fn a_row_with_no_partner_is_unmatched_only_when_the_whole_range_was_read() {
        let left = [row("book-1", "R1", "5")];
        assert_eq!(
            reconcile(&left, &[], &TolerancePolicy::default(), true).unmatched,
            vec!["book-1".to_owned()]
        );
        assert_eq!(
            reconcile(&left, &[], &TolerancePolicy::default(), false).unknown,
            vec!["book-1".to_owned()]
        );
    }

    #[test]
    fn a_reference_match_is_taken_once() {
        let outcome = reconcile(
            &[row("book-1", "R1", "5"), row("book-2", "R2", "5")],
            &[row("bank-1", "R1", "5"), row("bank-2", "R2", "5")],
            &TolerancePolicy::default(),
            true,
        );
        assert_eq!(outcome.matched.len(), 2);
    }
}
