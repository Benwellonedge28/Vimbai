//! Numbers in a language's own writing.

mod decimals;
mod grouping;

pub use decimals::{format_number, Places, Written};
pub(crate) use grouping::group;
