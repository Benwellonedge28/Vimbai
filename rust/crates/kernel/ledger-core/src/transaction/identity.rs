//! A transaction's identity before and after it is written. Re-exported from the model so both share one type.

pub use crate::model::transaction_reference::TransactionRef;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::OperationId;

    #[test]
    fn a_request_is_not_yet_an_entry() {
        assert_eq!(
            TransactionRef::Requested(OperationId::new("op").unwrap()).entry(),
            None
        );
    }
}
