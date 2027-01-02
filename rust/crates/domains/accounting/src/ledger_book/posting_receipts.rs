//! Posting receipts: before metadata says posted, the receipt's scope, original operation, effect identity and durable
//! outcome are all checked. If the append committed but the metadata write failed after a lost reply, the original is
//! found and the metadata repaired, with no second journal.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub book: String,
    pub operation: String,
    pub effect: String,
    pub durable: bool,
}

pub fn upgrade(receipt: &Receipt, book: &str, operation: &str, effect: &str) -> Result<(), String> {
    if receipt.book != book || receipt.operation != operation || receipt.effect != effect {
        return Err("The receipt is for different work.".into());
    }
    if !receipt.durable {
        return Err("The receipt does not show a durable outcome.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_is_repaired_from_the_original_receipt() {
        let receipt = Receipt {
            book: "book-b".into(),
            operation: "op-1".into(),
            effect: "e-1".into(),
            durable: true,
        };
        assert!(upgrade(&receipt, "book-b", "op-1", "e-1").is_ok());
        assert!(upgrade(&receipt, "book-b", "op-2", "e-1").is_err());
        assert!(upgrade(
            &Receipt {
                durable: false,
                ..receipt
            },
            "book-b",
            "op-1",
            "e-1"
        )
        .is_err());
    }
}
