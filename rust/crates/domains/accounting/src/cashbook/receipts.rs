//! Receipts: an inflow is recognised only from facts its owner supports and an independently verified source.

pub fn recognised(owner_supported: bool, independently_verified: bool) -> bool {
    owner_supported && independently_verified
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_conditions_are_needed() {
        assert!(!recognised(true, false));
        assert!(recognised(true, true));
    }
}
