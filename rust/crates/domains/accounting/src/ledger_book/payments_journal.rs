//! The payments journal: a payment is recorded as applied only with a verified settlement and allocation. Seeing it on the
//! bank statement does not show how it was applied.

pub fn applied(settlement_verified: bool, allocation: Option<&str>, _bank_observed: bool) -> bool {
    settlement_verified && allocation.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bank_line_is_not_an_application() {
        assert!(!applied(false, None, true));
        assert!(applied(true, Some("bill-4"), false));
    }
}
