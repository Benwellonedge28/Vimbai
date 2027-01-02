//! Debit notes: matched to the original bill and the amount still eligible. No refund or payment is invented, and a note
//! with no confirmed application leaves the payable as it was.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Note {
    Observed { amount: Money },
    Applicable { bill: String, amount: Money },
}

pub fn match_note(bill: Option<&str>, amount: &Money, eligible: &Money) -> Note {
    match bill {
        Some(bill) if !eligible.minus(amount).is_negative() => Note::Applicable {
            bill: bill.into(),
            amount: amount.clone(),
        },
        _ => Note::Observed {
            amount: amount.clone(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmatched_note_is_only_observed() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            match_note(None, &money("5"), &money("100")),
            Note::Observed { amount: money("5") }
        );
        assert_eq!(
            match_note(Some("bill-1"), &money("5"), &money("100")),
            Note::Applicable {
                bill: "bill-1".into(),
                amount: money("5")
            }
        );
        assert_eq!(
            match_note(Some("bill-1"), &money("500"), &money("100")),
            Note::Observed {
                amount: money("500")
            }
        );
    }
}
