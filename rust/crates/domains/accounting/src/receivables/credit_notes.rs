//! Credit notes: an approved, exact credit linked to the issued invoice version. A credit note does not mean cash was
//! refunded, and with no applied record its application is unknown.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct CreditNote {
    pub invoice: String,
    pub invoice_version: u32,
    pub amount: Money,
    pub applied: Option<bool>,
    pub refunded: bool,
}

pub fn issue(
    invoice: &str,
    invoice_version: u32,
    amount: &Money,
    approved: bool,
) -> Result<CreditNote, String> {
    if !approved {
        return Err("The credit is not approved.".into());
    }
    Ok(CreditNote {
        invoice: invoice.into(),
        invoice_version,
        amount: amount.clone(),
        applied: None,
        refunded: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credit_is_not_a_refund() {
        let note = issue("inv-1", 2, &Money::parse("5").unwrap(), true).unwrap();
        assert_eq!((note.applied, note.refunded), (None, false));
        assert!(issue("inv-1", 2, &Money::parse("5").unwrap(), false).is_err());
    }
}
