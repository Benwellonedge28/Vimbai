//! The core financial statements: financial position, profit or loss, comprehensive income, changes in equity, cash
//! flows and the trading account. Each is versioned and read at one coherent scope and cut; drawing the document is
//! someone else's job.

pub mod cash_flow;
pub mod changes_in_equity;
pub mod comprehensive_income;
pub mod financial_position;
pub mod profit_or_loss;
pub mod trading_account;

use super::Cut;

/// A set of statements must all be read at the same cut.
pub fn coherent(cuts: &[&Cut]) -> Result<(), String> {
    match cuts.split_first() {
        Some((first, rest)) => rest.iter().try_for_each(|cut| first.compatible(cut)),
        None => Err("There are no statements.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statements_share_one_cut() {
        let january = Cut::new("book-b", "2027-01-31");
        assert!(coherent(&[&january, &january]).is_ok());
        assert!(coherent(&[&january, &Cut::new("book-b", "2027-02-28")]).is_err());
    }
}
