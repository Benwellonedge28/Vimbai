//! Amounts of money with their currency: adding, comparing, dividing, rounding and sharing them out.
//!
//! [`Money`](crate::Money) stays the only money type. Nothing here says how many decimal places a currency has, which rounding is
//! right, or what an exchange rate is; the caller brings those.

pub mod allocation;
pub mod arithmetic;
pub mod conversion;
pub mod representation;
pub mod validation;
