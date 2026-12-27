//! One money made into another by law. It is not an exchange rate, and it never changes an entry already written.

mod event;
mod ratio;
mod redemption_terms;

pub(crate) use redemption_terms::every_redemption;

pub use event::Redenomination;
pub use ratio::RedenominationRatio;
pub use redemption_terms::RedemptionTerms;
