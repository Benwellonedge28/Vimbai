//! Recognising a receivable: needs a governed right to consideration. Creating an invoice alone is not enough, and where
//! the right is still conditional it is a contract asset instead.

#[derive(Debug, PartialEq, Eq)]
pub enum Right {
    Receivable,
    ContractAsset,
    None,
}

pub fn right(performed: bool, unconditional: bool, _invoice_created: bool) -> Right {
    match (performed, unconditional) {
        (_, true) => Right::Receivable,
        (true, false) => Right::ContractAsset,
        (false, false) => Right::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invoice_alone_is_not_a_receivable() {
        assert_eq!(right(false, false, true), Right::None);
        assert_eq!(right(true, false, false), Right::ContractAsset);
        assert_eq!(right(true, true, true), Right::Receivable);
    }
}
