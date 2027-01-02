//! Inventory returns: the customer's return accepted, the value restored to stock, the supplier's credit and the refund
//! are separate stages.

#[derive(Debug, Default)]
pub struct Return {
    pub accepted: bool,
    pub value_restored: bool,
    pub supplier_credit: bool,
    pub refunded: bool,
}

pub fn open_stages(item: &Return) -> Vec<&'static str> {
    [
        (item.accepted, "acceptance"),
        (item.value_restored, "restored value"),
        (item.supplier_credit, "supplier credit"),
        (item.refunded, "refund"),
    ]
    .into_iter()
    .filter(|(done, _)| !done)
    .map(|(_, name)| name)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_are_tracked_apart() {
        assert_eq!(
            open_stages(&Return {
                accepted: true,
                refunded: true,
                ..Return::default()
            }),
            vec!["restored value", "supplier credit"]
        );
    }
}
