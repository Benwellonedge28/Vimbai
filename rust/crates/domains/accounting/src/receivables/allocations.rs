//! Allocating receipts: only verified receipts are applied, to an exact invoice edition, and concurrent allocations cannot
//! take the invoice below zero.

use vimbai_common::Money;

use super::open_items::OpenItem;

pub fn allocate(
    item: &mut OpenItem,
    receipt: &str,
    verified: bool,
    amount: &Money,
    invoice_edition: u32,
    current_edition: u32,
) -> Result<Money, String> {
    if !verified {
        return Err("The receipt is not verified.".into());
    }
    if invoice_edition != current_edition {
        return Err("The invoice has changed since this allocation was prepared.".into());
    }
    if item.due().minus(amount).is_negative() {
        return Err("The allocation is more than what is due.".into());
    }
    item.applications.push((receipt.to_owned(), amount.clone()));
    Ok(item.due())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verified_receipt_reduces_the_due_amount_once_committed() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut item = OpenItem {
            invoice: "inv-1".into(),
            original: money("100"),
            adjustments: vec![],
            applications: vec![],
        };
        assert!(allocate(&mut item, "rcp-1", false, &money("30"), 1, 1).is_err());
        assert_eq!(item.due(), money("100"));
        assert_eq!(
            allocate(&mut item, "rcp-1", true, &money("30"), 1, 1).unwrap(),
            money("70")
        );
        assert!(allocate(&mut item, "rcp-2", true, &money("80"), 1, 1).is_err());
        assert!(allocate(&mut item, "rcp-3", true, &money("10"), 1, 2).is_err());
    }
}
