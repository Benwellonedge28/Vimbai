//! The subsidiary receipts journal: a receipt intent, never revenue unless that is supported on its own. A USD 10 receipt
//! with an unresolved classification stays an observed receipt.

#[derive(Debug, PartialEq, Eq)]
pub enum Receipt {
    Observed,
    Classified(String),
}

pub fn receipt(classification: Option<&str>) -> Receipt {
    classification.map_or(Receipt::Observed, |class| Receipt::Classified(class.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_received_is_not_revenue() {
        assert_eq!(receipt(None), Receipt::Observed);
        assert_eq!(
            receipt(Some("customer deposit")),
            Receipt::Classified("customer deposit".into())
        );
    }
}
