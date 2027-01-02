//! Settling indirect tax: a tax payment counts as applied only on authoritative settlement and allocation evidence. A
//! local "paid" label is not that.

pub fn applied(
    authoritative_settlement: bool,
    allocation: Option<&str>,
    _local_paid_label: bool,
) -> bool {
    authoritative_settlement && allocation.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paid_label_is_not_settlement() {
        assert!(!applied(false, None, true));
        assert!(applied(true, Some("return-2027-01"), false));
    }
}
