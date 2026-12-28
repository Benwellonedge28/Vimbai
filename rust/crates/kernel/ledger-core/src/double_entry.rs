//! Double-entry validation: the money rules of the ledger kernel.
//!
//! Balance is decided in exact money. The totals of the two sides are compared for equality and there is no tolerance: the
//! smallest difference is out of balance. An amount in a report leaves as text with every digit it has.

use serde::{Deserialize, Serialize};
use vimbai_common::money::Money;

/// One journal line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JournalLine {
    pub debit: Money,
    pub credit: Money,
}

impl JournalLine {
    pub fn new(debit: Money, credit: Money) -> Self {
        Self { debit, credit }
    }
}

/// A double-entry rule violation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "code", content = "detail", rename_all = "snake_case")]
pub enum ValidationError {
    /// A line moved money on both sides at once.
    LineMovesBothSides { line: usize },
    /// A line moved no money at all.
    LineMovesNothing { line: usize },
    /// Negative amount.
    InvalidAmount { line: usize },
    /// Fewer than two lines: not an entry.
    TooFewLines { lines: usize },
    /// Debits and credits do not sum to the same total.
    Unbalanced { debits: Money, credits: Money },
}

/// Outcome of validating a journal entry's lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub total_debits: Money,
    pub total_credits: Money,
    pub errors: Vec<ValidationError>,
}

/// Validates a candidate journal entry's lines against double-entry rules.
///
/// Rules:
/// * at least two lines;
/// * every line is non-negative on both sides;
/// * a line moves exactly one side (debit XOR credit, and that side > 0);
/// * total debits == total credits, exactly.
pub fn validate_lines(lines: &[JournalLine]) -> ValidationReport {
    let lines: Vec<(Money, Money)> = lines
        .iter()
        .map(|line| (line.debit.clone(), line.credit.clone()))
        .collect();
    validate_money_lines(&lines)
}

/// The same rules over plain pairs of debit and credit. This is the kernel's authority: there is one implementation of
/// double entry rather than one per caller.
pub fn validate_money_lines(lines: &[(Money, Money)]) -> ValidationReport {
    let mut errors = Vec::new();

    if lines.len() < 2 {
        errors.push(ValidationError::TooFewLines { lines: lines.len() });
    }

    let mut debits = Money::zero();
    let mut credits = Money::zero();
    let mut amounts_valid = true;

    for (i, (debit, credit)) in lines.iter().enumerate() {
        if debit.is_negative() || credit.is_negative() {
            errors.push(ValidationError::InvalidAmount { line: i });
            amounts_valid = false;
            continue;
        }
        let moves_debit = !debit.is_zero();
        let moves_credit = !credit.is_zero();
        if moves_debit && moves_credit {
            errors.push(ValidationError::LineMovesBothSides { line: i });
            amounts_valid = false;
            continue;
        }
        if !moves_debit && !moves_credit {
            errors.push(ValidationError::LineMovesNothing { line: i });
            amounts_valid = false;
            continue;
        }
        debits = debits.plus(debit);
        credits = credits.plus(credit);
    }

    // Only judge balance when the individual lines were structurally valid: a line that moved nothing, both sides or
    // something unreadable is reported on its own, and its amount is not a figure to weigh the entry against.
    if amounts_valid
        && errors
            .iter()
            .all(|e| matches!(e, ValidationError::TooFewLines { .. }))
        && !lines.is_empty()
        && debits != credits
    {
        errors.push(ValidationError::Unbalanced {
            debits: debits.clone(),
            credits: credits.clone(),
        });
    }

    ValidationReport {
        valid: errors.is_empty(),
        total_debits: debits,
        total_credits: credits,
        errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(lines: &[(&str, &str)]) -> ValidationReport {
        let read = |text: &str| Money::parse(text).expect("an amount");
        let lines: Vec<JournalLine> = lines
            .iter()
            .map(|(debit, credit)| JournalLine::new(read(debit), read(credit)))
            .collect();
        validate_lines(&lines)
    }

    #[test]
    fn accepts_a_balanced_entry() {
        let report = check(&[("100", "0"), ("0", "100")]);
        assert!(report.valid);
        assert_eq!(report.total_debits, Money::from_i64(100));
        assert_eq!(report.total_credits, Money::from_i64(100));
    }

    #[test]
    fn the_smallest_difference_is_out_of_balance_at_any_size() {
        for (debit, credit) in [
            ("100", "90"),
            ("100", "99.99"),
            ("0.3", "0.30000000000000004"),
            (
                "123456789012345678901234567890.01",
                "123456789012345678901234567890.02",
            ),
        ] {
            let report = check(&[(debit, "0"), ("0", credit)]);
            assert!(!report.valid);
            assert!(
                matches!(&report.errors[0], ValidationError::Unbalanced { debits, .. }
                    if *debits == Money::parse(debit).expect("an amount")),
                "{debit} {credit} {:?}",
                report.errors
            );
        }
    }

    #[test]
    fn rejects_a_line_on_both_sides() {
        let report = check(&[("100", "100"), ("0", "0")]);
        assert!(matches!(
            report.errors[0],
            ValidationError::LineMovesBothSides { line: 0 }
        ));
    }

    #[test]
    fn rejects_a_line_that_moves_nothing() {
        let report = check(&[("0", "0"), ("5", "0")]);
        assert!(matches!(
            report.errors[0],
            ValidationError::LineMovesNothing { line: 0 }
        ));
    }

    #[test]
    fn rejects_an_amount_below_zero() {
        let report = check(&[("-1", "0"), ("0", "-1")]);
        assert!(matches!(
            report.errors[0],
            ValidationError::InvalidAmount { line: 0 }
        ));
    }

    #[test]
    fn rejects_a_single_line() {
        let report = check(&[("100", "0")]);
        assert!(matches!(
            report.errors[0],
            ValidationError::TooFewLines { lines: 1 }
        ));
    }

    #[test]
    fn a_report_is_written_with_every_digit() {
        let report = check(&[("9007199254740993.01", "0"), ("0", "1")]);
        let written = serde_json::to_value(&report).expect("json");
        assert_eq!(written["total_debits"], "9007199254740993.01");
        assert_eq!(
            written["errors"][0]["detail"]["debits"],
            "9007199254740993.01"
        );
    }

    #[test]
    fn sums_a_long_column_without_drift() {
        // ten thousand lines of 0.01 against one line of 100
        let mut lines = vec![("0.01", "0"); 10_000];
        lines.push(("0", "100"));
        let report = check(&lines);
        assert!(report.valid, "{:?}", report.errors);
        assert_eq!(report.total_debits, Money::from_i64(100));
    }
}
