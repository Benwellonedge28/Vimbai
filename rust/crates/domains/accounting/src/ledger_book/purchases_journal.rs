//! The purchases journal: a purchase is bound to accepted goods or services, or to authoritative liability treatment, with
//! its source documents. A purchase order alone is not a payable.

pub fn payable(accepted: bool, liability_treatment: bool, _purchase_order: bool) -> bool {
    accepted || liability_treatment
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_alone_is_not_a_payable() {
        assert!(!payable(false, false, true));
        assert!(payable(true, false, true));
    }
}
