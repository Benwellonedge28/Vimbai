//! Who recognises, claims or disputes a place, as each source says. Claims are kept side by side and never settled here.

mod recognition_claim;
mod recognition_position;

pub use recognition_claim::{claims_about, RecognitionClaim};
pub use recognition_position::RecognitionPosition;
