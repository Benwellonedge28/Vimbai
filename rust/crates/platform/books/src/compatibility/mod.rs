//! Compatibility with Books opened before this crate: their records, tiers, memberships, metadata, key envelopes and sync
//! state, read as they were written. A migration is checked by the ids it carried and the owners they join, never by
//! counts alone, and nothing verified is replaced without evidence linked to it.

pub mod api_compatibility;
pub mod legacy_book;
pub mod legacy_key_envelopes;
pub mod legacy_membership;
pub mod legacy_metadata;
pub mod legacy_sync;
pub mod legacy_tiers;
pub mod migration;
pub mod record_mapping;
pub mod verification;
