//! Non-exchange revenue, such as taxes and grants: needs the edition's approved rule mapping and qualified transaction
//! facts. A bank receipt alone does not show it was earned.

pub fn recognisable(rule_mapped: bool, stipulations_met: bool, bank_receipt_only: bool) -> bool {
    rule_mapped && stipulations_met && !bank_receipt_only
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_alone_is_not_earned() {
        assert!(!recognisable(true, false, true));
        assert!(recognisable(true, true, false));
        assert!(!recognisable(false, true, false));
    }
}
