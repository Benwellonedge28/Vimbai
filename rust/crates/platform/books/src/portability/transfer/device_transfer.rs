//! Sending a Book to another device. The transfer record keeps the original Book and, separately, what the receiving
//! device later reports about importing it. A transport receipt shows neither membership nor a finished import.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceTransfer {
    pub book: String,
    pub transport_received: bool,
    pub import_reported: Option<bool>,
}

pub fn imported(transfer: &DeviceTransfer) -> bool {
    transfer.import_reported == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_is_not_an_import() {
        let transfer = DeviceTransfer {
            book: "b".into(),
            transport_received: true,
            import_reported: None,
        };
        assert!(!imported(&transfer));
    }
}
