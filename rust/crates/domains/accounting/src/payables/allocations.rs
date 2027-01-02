//! Allocating to payables: a qualified settlement or debit note is applied exactly once. Applying across suppliers, across
//! currencies or beyond what is owed is refused.

use std::collections::BTreeSet;

use vimbai_common::Money;

use super::open_items::SupplierItem;

pub struct Applying<'a> {
    pub source: &'a str,
    pub supplier: &'a str,
    pub currency: &'a str,
    pub amount: Money,
}

pub fn apply(
    done: &mut BTreeSet<String>,
    item: &mut SupplierItem,
    item_supplier: &str,
    applying: &Applying,
) -> Result<Money, String> {
    if applying.supplier != item_supplier {
        return Err("The payment belongs to another supplier.".into());
    }
    if applying.currency != item.currency {
        return Err("The payment is in another currency.".into());
    }
    if item.residual().minus(&applying.amount).is_negative() {
        return Err("That is more than is owed.".into());
    }
    if !done.insert(applying.source.to_owned()) {
        return Err(format!("{} has already been applied.", applying.source));
    }
    item.applied
        .push((applying.source.to_owned(), applying.amount.clone()));
    Ok(item.residual())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_source_applies_once_and_within_limits() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut item = SupplierItem {
            invoice: "bill-1".into(),
            currency: "USD".into(),
            original: money("100"),
            applied: vec![],
            contested: Money::zero(),
            unapplied_payments: Money::zero(),
        };
        let mut done = BTreeSet::new();
        let payment = Applying {
            source: "pay-1",
            supplier: "sup-1",
            currency: "USD",
            amount: money("30"),
        };
        assert_eq!(
            apply(&mut done, &mut item, "sup-1", &payment).unwrap(),
            money("70")
        );
        assert!(apply(&mut done, &mut item, "sup-1", &payment).is_err());
        assert!(apply(
            &mut done,
            &mut item,
            "sup-2",
            &Applying {
                source: "pay-2",
                ..payment
            }
        )
        .is_err());
    }
}
