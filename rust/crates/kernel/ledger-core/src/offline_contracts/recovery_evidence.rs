//! When a device is restored, work it had not yet sent comes back with its original identity, marked not yet sent. It is never treated as
//! new work from a newly enrolled device.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub original_operation: String,
    pub device: String,
    pub sent: bool,
}

/// The pending work as it comes back on `restored_on`: still the original device's, still not sent.
pub fn restored(pending: &[Pending], restored_on: &str) -> Vec<(Pending, String)> {
    pending
        .iter()
        .map(|one| {
            (
                Pending {
                    sent: false,
                    ..one.clone()
                },
                restored_on.to_owned(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_work_keeps_its_original_identity_and_device() {
        let before = [Pending {
            original_operation: "op-7".into(),
            device: "phone-a".into(),
            sent: false,
        }];
        let after = restored(&before, "phone-b");
        assert_eq!(after[0].0.original_operation, "op-7");
        assert_eq!(after[0].0.device, "phone-a");
        assert!(!after[0].0.sent);
        assert_eq!(after[0].1, "phone-b");
    }
}
