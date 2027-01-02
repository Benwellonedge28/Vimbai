#![forbid(unsafe_code)]
//! The terms of an agreement: who is party to it, the price, when each part is due, the conditions, the obligations, how the terms
//! changed over time and what has been performed.
//!
//! The terms say what was agreed; they decide nothing else. A delivery accepted is not a payment, an approval is not a settlement, and
//! nothing here posts: Accounting decides what any of it means for the books. A condition with no evidence is unresolved and never
//! switches an obligation on. Nothing reads a clock, a file or the network.

mod error;

pub mod amendments;
pub mod conditions;
pub mod consideration;
pub mod historical;
pub mod identity;
pub mod obligations;
pub mod parties;
pub mod payment_terms;
pub mod performance;
pub mod terms;

pub use error::ContractError;

#[cfg(test)]
pub(crate) mod tests {
    use vimbai_common::temporal::{read_date, CivilDate};
    use vimbai_common::Money;

    pub fn day(text: &str) -> CivilDate {
        read_date(text).expect("a date")
    }

    pub fn money(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }
}
