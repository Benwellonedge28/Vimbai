//! Where a record stands on a device: when it reached the device and when the device took it in, kept apart from where the server
//! recorded it. Only the server's position is the ledger's.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceTrace {
    pub delivered_at: Option<u64>,
    pub adopted_at: Option<u64>,
    pub recorded_position: Option<u64>,
}

impl DeviceTrace {
    /// Final only once the server has recorded it, whatever the device has done.
    pub fn is_final(&self) -> bool {
        self.recorded_position.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_the_device_took_in_is_not_final_until_the_server_records_it() {
        let on_device = DeviceTrace {
            delivered_at: Some(1),
            adopted_at: Some(2),
            recorded_position: None,
        };
        assert!(!on_device.is_final());
        assert!(DeviceTrace {
            recorded_position: Some(40),
            ..on_device
        }
        .is_final());
    }
}
