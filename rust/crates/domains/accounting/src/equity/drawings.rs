//! Drawings: an owner taking money out is kept apart from an expense and from moving money between the business's own
//! accounts.

#[derive(Debug, PartialEq, Eq)]
pub enum Outflow {
    Drawing,
    Expense,
    InternalTransfer,
    Unclassified,
}

pub fn classify(to_owner: bool, business_purpose: bool, to_own_account: bool) -> Outflow {
    match (to_owner, business_purpose, to_own_account) {
        (true, false, false) => Outflow::Drawing,
        (false, true, false) => Outflow::Expense,
        (false, _, true) => Outflow::InternalTransfer,
        _ => Outflow::Unclassified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_withdrawals_are_not_expenses() {
        assert_eq!(classify(true, false, false), Outflow::Drawing);
        assert_eq!(classify(true, true, false), Outflow::Unclassified);
    }
}
