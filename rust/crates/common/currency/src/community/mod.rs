//! Money that a group of people keeps among themselves.

mod community_currency;
mod community_reference;

pub use community_currency::{community_currency, CommunityKind};
pub use community_reference::CommunityReference;
