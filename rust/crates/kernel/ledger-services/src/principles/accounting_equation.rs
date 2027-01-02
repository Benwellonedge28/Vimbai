//! The accounting equation over figures a caller gives, said as an explanation. Equal terms read from unqualified sources are shown
//! as illustrative: the equation holding on figures nobody vouched for proves nothing about a Book.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquationView {
    pub assets: Money,
    pub liabilities_and_equity: Money,
    pub holds: bool,
    /// Whether the figures came from a Book's own statements. When they did not, the view is an illustration.
    pub qualified: bool,
}

pub fn explain(assets: Money, liabilities: Money, equity: Money, qualified: bool) -> EquationView {
    let right = liabilities.plus(&equity);
    EquationView {
        holds: assets == right,
        assets,
        liabilities_and_equity: right,
        qualified,
    }
}

/// The equation for a Book's own balance sheet, read by the ledger's services.
pub fn of_sheet(sheet: &crate::statements::BalanceSheet) -> EquationView {
    explain(
        sheet.total_assets.clone(),
        sheet.total_liabilities.clone(),
        sheet.total_equity.clone(),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_and_ten_from_nowhere_is_an_illustration() {
        let view = explain(
            Money::parse("10").unwrap(),
            Money::parse("4").unwrap(),
            Money::parse("6").unwrap(),
            false,
        );
        assert!(view.holds);
        assert!(!view.qualified);
    }
}
