//! Expense recognition: from evidence that something was consumed or owed, with its scope and service period. Paying for
//! it later does not recognise it again.

use std::collections::BTreeSet;

#[derive(Default)]
pub struct Expenses(BTreeSet<String>);

impl Expenses {
    /// Recognise on consumption; settlement of the same item adds nothing.
    pub fn on_consumption(&mut self, item: &str) -> bool {
        self.0.insert(item.to_owned())
    }

    pub fn on_settlement(&self, item: &str) -> bool {
        let _ = item;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_does_not_duplicate_the_expense() {
        let mut expenses = Expenses::default();
        assert!(expenses.on_consumption("electricity-jan"));
        assert!(!expenses.on_settlement("electricity-jan"));
        assert!(!expenses.on_consumption("electricity-jan"));
    }
}
