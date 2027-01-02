//! Dividends: an approved declaration, the eligible basis and exact evidence of payment and application. Journal text that
//! says "paid" is not that evidence.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Payment {
    Verified(String),
    Unknown,
}

pub fn per_share(total: &Money, eligible_shares: &Money, places: i64) -> Result<Money, String> {
    if eligible_shares.is_zero() {
        return Err("There are no eligible shares.".into());
    }
    Ok(total.over(eligible_shares).round_half_up(places))
}

pub fn payment(receipt: Option<&str>, _journal_says_paid: bool) -> Payment {
    receipt.map_or(Payment::Unknown, |receipt| {
        Payment::Verified(receipt.into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_text_does_not_prove_payment() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(payment(None, true), Payment::Unknown);
        assert_eq!(
            per_share(&money("100"), &money("400"), 4).unwrap(),
            money("0.25")
        );
    }
}
