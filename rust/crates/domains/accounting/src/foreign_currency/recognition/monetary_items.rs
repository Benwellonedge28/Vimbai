//! Monetary items: claims or obligations settled in a fixed or determinable amount of a currency. Their remaining nominal
//! exposure is kept.

pub fn is_monetary(fixed_or_determinable: bool) -> bool {
    fixed_or_determinable
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receivable_is_monetary_and_stock_is_not() {
        assert!(is_monetary(true));
        assert!(!is_monetary(false));
    }
}
