//! A receipt, which can mean three different things: goods physically received, cash received, or a document an issuer
//! gave. The evidence says which.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptKind {
    Goods,
    Cash,
    IssuedDocument,
}

pub fn parse(tag: &str) -> Option<ReceiptKind> {
    match tag {
        "goods" => Some(ReceiptKind::Goods),
        "cash" => Some(ReceiptKind::Cash),
        "document" => Some(ReceiptKind::IssuedDocument),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_untagged_receipt_is_not_guessed() {
        assert_eq!(parse("cash"), Some(ReceiptKind::Cash));
        assert_eq!(parse("receipt"), None);
    }
}
