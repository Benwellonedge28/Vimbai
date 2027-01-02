//! A change in value with no cash, such as depreciation or a revaluation. It implies no settlement and no cash flow.

pub fn implies_cash_flow() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_noncash_event_moves_no_cash() {
        assert!(!implies_cash_flow());
    }
}
