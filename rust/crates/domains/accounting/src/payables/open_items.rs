//! Supplier open items: the invoice id, its currency and the residual as of a date, with contested amounts and unapplied
//! payments held in their own positions. An original of USD 20 with an applied adjustment of USD 2 leaves 18.

use vimbai_common::Money;

#[derive(Debug)]
pub struct SupplierItem {
    pub invoice: String,
    pub currency: String,
    pub original: Money,
    pub applied: Vec<(String, Money)>,
    pub contested: Money,
    pub unapplied_payments: Money,
}

impl SupplierItem {
    pub fn residual(&self) -> Money {
        let mut left = self.original.clone();
        for (_, amount) in &self.applied {
            left = left.minus(amount);
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_applied_amounts_reduce_the_residual() {
        let money = |text: &str| Money::parse(text).unwrap();
        let item = SupplierItem {
            invoice: "P".into(),
            currency: "USD".into(),
            original: money("20"),
            applied: vec![("adj-1".into(), money("2"))],
            contested: Money::zero(),
            unapplied_payments: money("30"),
        };
        assert_eq!(item.residual(), money("18"));
    }
}
