//! Recognising inventory: needs control and stock facts confirmed by the owner. A goods receipt on its own does not prove
//! ownership.

pub fn recognised(
    owner_confirmed_control: bool,
    stock_confirmed: bool,
    _goods_receipt: bool,
) -> bool {
    owner_confirmed_control && stock_confirmed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_is_not_ownership() {
        assert!(!recognised(false, true, true));
        assert!(recognised(true, true, false));
    }
}
