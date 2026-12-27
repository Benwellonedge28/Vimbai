//! States that share one money.

mod membership;
mod membership_history;
mod shared_currency;
mod union_reference;

pub(crate) use shared_currency::every_union;

pub use membership::Membership;
pub use union_reference::MonetaryUnion;
