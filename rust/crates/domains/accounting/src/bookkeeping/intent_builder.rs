//! Building a posting intent: balanced, in exact money, with a stable operation identity and its evidence. Incomplete input
//! never yields an intent; a candidate with no currency stays incomplete.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Intent {
    pub operation: String,
    pub currency: String,
    pub lines: Vec<(String, Money, Money)>,
    pub evidence: Vec<String>,
}

pub fn build(
    operation: &str,
    currency: Option<&str>,
    lines: &[(&str, Money, Money)],
    evidence: &[&str],
) -> Result<Intent, String> {
    let currency = currency.ok_or("The candidate has no currency.")?;
    if evidence.is_empty() {
        return Err("The candidate has no evidence.".into());
    }
    let (debits, credits) = lines.iter().fold(
        (Money::zero(), Money::zero()),
        |(debits, credits), (_, debit, credit)| (debits.plus(debit), credits.plus(credit)),
    );
    if debits != credits || debits.is_zero() {
        return Err("The candidate does not balance.".into());
    }
    Ok(Intent {
        operation: operation.into(),
        currency: currency.into(),
        lines: lines
            .iter()
            .map(|(account, debit, credit)| ((*account).to_owned(), debit.clone(), credit.clone()))
            .collect(),
        evidence: evidence.iter().map(|item| (*item).to_owned()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_input_issues_nothing() {
        let money = |text: &str| Money::parse(text).unwrap();
        let lines = [
            ("receivable", money("100"), Money::zero()),
            ("revenue", Money::zero(), money("100")),
        ];
        assert!(build("op-1", None, &lines, &["inv-1"]).is_err());
        assert!(build("op-1", Some("USD"), &lines, &[]).is_err());
        assert_eq!(
            build("op-1", Some("USD"), &lines, &["inv-1"])
                .unwrap()
                .operation,
            "op-1"
        );
    }
}
