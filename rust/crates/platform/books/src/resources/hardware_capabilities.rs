//! What a device says it can do (memory, storage free), used only to size budgets. It never decides who may do what.

use super::Budget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    pub memory_bytes: u64,
    pub storage_free_bytes: u64,
}

/// Budgets sized to a device: a quarter of its memory, and its free storage less a tenth kept spare.
pub fn budgets(device: Device) -> (Budget, Budget) {
    (
        Budget::new(device.memory_bytes / 4),
        Budget::new(device.storage_free_bytes - device.storage_free_bytes / 10),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_leave_room_on_the_device() {
        let (memory, storage) = budgets(Device {
            memory_bytes: 4_000,
            storage_free_bytes: 1_000,
        });
        assert_eq!(memory.limit, 1_000);
        assert_eq!(storage.limit, 900);
    }
}
