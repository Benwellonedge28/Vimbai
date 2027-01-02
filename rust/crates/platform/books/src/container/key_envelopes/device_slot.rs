//! A slot for a device, scoped to the package and the device reference edition the device owner gave. A device's name
//! is a label, not the authority of that device today.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSlot {
    pub package: String,
    pub device_ref: String,
    pub device_edition: u32,
    pub label: String,
}

pub fn for_device(
    slot: &DeviceSlot,
    package: &str,
    device_ref: &str,
    current_edition: u32,
) -> bool {
    slot.package == package
        && slot.device_ref == device_ref
        && slot.device_edition == current_edition
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relabelled_or_newer_device_does_not_match() {
        let slot = DeviceSlot {
            package: "p".into(),
            device_ref: "dev-1".into(),
            device_edition: 2,
            label: "Rudo's phone".into(),
        };
        assert!(for_device(&slot, "p", "dev-1", 2));
        assert!(!for_device(&slot, "p", "dev-1", 3));
        assert!(!for_device(&slot, "p", "Rudo's phone", 2));
    }
}
