//! The permission a device recorded for its offline work. On reconnecting, permission is checked again.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedPermission {
    pub decision: String,
    pub book: String,
}
