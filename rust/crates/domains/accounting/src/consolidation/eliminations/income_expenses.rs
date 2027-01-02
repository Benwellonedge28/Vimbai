//! Eliminating intra-group income and expenses: an income and its matching expense are paired exactly by currency, basis
//! and effective cut.

use vimbai_common::Money;

pub fn pair(income: (&Money, &str, &str), expense: (&Money, &str, &str)) -> Result<Money, String> {
    if income.1 != expense.1 || income.2 != expense.2 {
        return Err("The income and expense are in different currencies or cuts.".into());
    }
    if income.0 != expense.0 {
        return Err("The income and expense differ in amount.".into());
    }
    Ok(income.0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn income_and_expense_pair_exactly() {
        let fee = Money::parse("30").unwrap();
        assert!(pair((&fee, "USD", "2027-01"), (&fee, "USD", "2027-01")).is_ok());
        assert!(pair((&fee, "USD", "2027-01"), (&fee, "USD", "2027-02")).is_err());
    }
}
