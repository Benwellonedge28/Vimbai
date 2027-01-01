//! Each money is conserved on its own: debits equal credits in it, whatever the other monies do. Nothing is converted to make it so.

pub use crate::currency::balance_constraints::{by_currency, each_currency_balances};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn a_dollar_surplus_does_not_cover_a_euro_deficit() {
        let mut euro = line("3", "fx", "0", "1");
        euro.currency = "EUR".into();
        let lines = [
            line("1", "cash", "11", "0"),
            line("2", "sales", "0", "10"),
            euro,
        ];
        assert!(each_currency_balances(&lines).is_err());
        assert_eq!(by_currency(&lines).len(), 2);
    }
}
