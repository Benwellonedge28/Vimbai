//! Equity accounting: the accounting treatment of equity. The legal share register, custody and paying out distributions
//! belong elsewhere. A USD 100 dividend declared, with a posted liability and no verified payment, keeps its declaration
//! and payable; the payment stays unknown.

pub mod capital_accounts;
pub mod changes_in_equity;
pub mod distributions;
pub mod dividends;
pub mod drawings;
pub mod ownership_contributions;
pub mod reserves;
pub mod retained_earnings;
pub mod share_capital;

/// What a notice of an equity event shows next to what has been observed in the register and the accounts.
#[derive(Debug, PartialEq, Eq)]
pub struct Observed {
    pub notice: Option<String>,
    pub register_changed: Option<bool>,
    pub accounting_receipt: Option<String>,
}

impl Observed {
    pub fn verified(&self) -> bool {
        self.register_changed == Some(true) && self.accounting_receipt.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_alone_is_not_verified() {
        let observed = Observed {
            notice: Some("issue 5 units".into()),
            register_changed: None,
            accounting_receipt: None,
        };
        assert!(!observed.verified());
    }
}
