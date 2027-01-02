//! Where backups go: this device, external storage, removable media or a storage provider. Registering a destination
//! says where copies may go; it is not a copy.

pub mod external;
pub mod local;
pub mod provider;
pub mod removable;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    pub id: String,
    pub kind: &'static str,
    pub edition: u32,
    pub backups_written: usize,
}

impl Destination {
    pub fn holds_a_backup(&self) -> bool {
        self.backups_written > 0
    }
}
