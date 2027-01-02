//! Carry forward: permanent balances (assets, liabilities, equity) open the next year by reference. Income and expense
//! balances are not booked again.

use vimbai_common::Money;

pub fn carry(balances: &[(&str, &str, Money)]) -> Vec<(String, Money)> {
    balances
        .iter()
        .filter(|(_, category, _)| matches!(*category, "asset" | "liability" | "equity"))
        .map(|(account, _, amount)| ((*account).to_owned(), amount.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_permanent_balances_carry() {
        let money = |text: &str| Money::parse(text).unwrap();
        let carried = carry(&[
            ("bank", "asset", money("900")),
            ("sales", "income", money("1000")),
            ("retained", "equity", money("700")),
        ]);
        assert_eq!(carried.len(), 2);
    }
}
