//! The receipts journal: evidence that money was accepted is kept apart from goods received and from how the payer's money
//! was allocated.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    pub money_accepted: bool,
    pub goods_received: bool,
    pub allocated_to: Option<String>,
}

pub fn journal(receipt: &Receipt) -> Option<&'static str> {
    receipt.money_accepted.then_some("receipts")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goods_received_is_not_a_cash_receipt() {
        assert_eq!(
            journal(&Receipt {
                goods_received: true,
                ..Receipt::default()
            }),
            None
        );
        assert_eq!(
            journal(&Receipt {
                money_accepted: true,
                ..Receipt::default()
            }),
            Some("receipts")
        );
    }
}
