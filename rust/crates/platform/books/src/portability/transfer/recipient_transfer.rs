//! Sending a package to a person. It is delivered only once the recipient's side reports it, for the exact package
//! sent.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipientTransfer {
    pub recipient: String,
    pub sent_container: String,
    pub received_container: Option<String>,
}

pub fn delivered(transfer: &RecipientTransfer) -> bool {
    transfer.received_container.as_deref() == Some(transfer.sent_container.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delivery_needs_the_recipients_report_of_the_same_package() {
        let sent = RecipientTransfer {
            recipient: "rudo".into(),
            sent_container: "vbook-1".into(),
            received_container: None,
        };
        assert!(!delivered(&sent));
        assert!(!delivered(&RecipientTransfer {
            received_container: Some("vbook-2".into()),
            ..sent.clone()
        }));
        assert!(delivered(&RecipientTransfer {
            received_container: Some("vbook-1".into()),
            ..sent
        }));
    }
}
