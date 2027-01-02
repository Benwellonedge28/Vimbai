//! The sync state of an older Book, as a restore brings it back. A restored device position is history: it cannot queue
//! a new write until the device is checked in again as it is today.

/// A device's sync position, and whether it came from a restore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicePosition {
    pub device: String,
    pub last_seen_seq: i64,
    pub restored: bool,
}

/// Whether the device may queue new work for the Book from this position.
pub fn may_enqueue(position: &DevicePosition, checked_in_since_restore: bool) -> bool {
    !position.restored || checked_in_since_restore
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restored_position_queues_nothing_until_the_device_checks_in() {
        let restored = DevicePosition {
            device: "phone".into(),
            last_seen_seq: 40,
            restored: true,
        };
        assert!(!may_enqueue(&restored, false));
        assert!(may_enqueue(&restored, true));
        assert!(may_enqueue(
            &DevicePosition {
                restored: false,
                ..restored
            },
            false
        ));
    }
}
