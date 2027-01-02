//! Recovering a written-off receivable: a receipt confirmed on its own, recognised under governance. The original invoice
//! is not recreated.

use vimbai_common::Money;

pub struct Recovery {
    pub written_off_invoice: String,
    pub receipt: String,
    pub amount: Money,
}

pub fn recover(
    written_off_invoice: &str,
    receipt: Option<&str>,
    amount: &Money,
) -> Result<Recovery, String> {
    Ok(Recovery {
        written_off_invoice: written_off_invoice.into(),
        receipt: receipt
            .ok_or("A recovery needs a confirmed receipt.")?
            .into(),
        amount: amount.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recovery_links_back_without_reopening() {
        let recovery = recover("inv-9", Some("rcp-44"), &Money::parse("20").unwrap()).unwrap();
        assert_eq!(recovery.written_off_invoice, "inv-9");
        assert!(recover("inv-9", None, &Money::parse("20").unwrap()).is_err());
    }
}
