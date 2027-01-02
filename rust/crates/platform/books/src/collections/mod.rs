//! Collections: a named set of records inside a Book, such as a folder of receipts, with its own index and protection.
//! A collection keeps its identity, what records it covers and its index edition; it never grants membership, changes
//! an owner or publishes a record, and a new Company does not inherit its predecessor's collections.

use crate::contracts::{Binding, Stage};
use crate::foundation::identity::BookId;

pub mod addition;
pub mod collection;
pub mod compatibility;
pub mod descriptor;
pub mod encrypted_index;
pub mod encryption;
pub mod extraction;
pub mod identity;
pub mod key_envelopes;
pub mod manifest;
pub mod membership;
pub mod references;
pub mod removal;
pub mod selective_access;
pub mod streaming;
pub mod verification;

/// A change to a collection (an addition or a removal), bound to its Book and edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub binding: Binding,
    pub collection: String,
    pub record: String,
    pub stage: Stage,
    pub verified: bool,
}

impl Change {
    pub fn new(book: &BookId, edition: u32, collection: &str, record: &str) -> Self {
        Change {
            binding: Binding::new(book, edition),
            collection: collection.to_owned(),
            record: record.to_owned(),
            stage: Stage::Planned,
            verified: false,
        }
    }

    pub fn in_effect(&self) -> bool {
        self.stage == Stage::Applied && self.verified
    }
}
