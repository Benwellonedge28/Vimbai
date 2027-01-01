//! What a device can say: confirmed through a cut, some work of its own unconfirmed, some refused, some in conflict.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceReport {
    pub confirmed_through: u64,
    pub provisional: usize,
    pub rejected: usize,
    pub conflicting: usize,
}
