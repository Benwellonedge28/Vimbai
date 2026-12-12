//! Host-configured limits that a signed offline lease cannot enlarge.

use std::{
    collections::BTreeSet,
    num::{NonZeroU64, NonZeroUsize},
};

use super::scope::JournalOperation;

pub struct LeaseRestrictions {
    pub maximum_duration: NonZeroU64,
    pub maximum_commands: NonZeroU64,
    pub lease_bytes: NonZeroUsize,
    pub submission_bytes: NonZeroUsize,
    pub command_bytes: NonZeroUsize,
    pub allowed_operations: BTreeSet<JournalOperation>,
}
