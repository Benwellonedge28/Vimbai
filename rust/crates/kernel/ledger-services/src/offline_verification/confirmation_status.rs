//! Where a device's work stands: saved on the device, accepted to send, applied by the server, posted to the ledger. Each is its own.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confirmation {
    SavedLocally,
    AcceptedForSync,
    Applied,
    Posted,
}
