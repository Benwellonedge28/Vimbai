//! The groups of a Book's chart of accounts, such as "Current assets" under "Assets", and the totals of each on a day.
//!
//! A Book makes its own groups: there is no list that every business must use. Each group has a code and a name and may sit under
//! one other group; each account is in at most one group at a time. A change of name or place starts on a day and leaves earlier
//! days as they were, so last year's report still reads with last year's groups. A group says where an account is shown; it never
//! changes what the account is or how it is posted.

mod aggregation;
pub mod cycle_detection;
pub mod parentage;
mod tree;

pub use aggregation::totals;
pub use tree::{change_group, groups_on, make_group, place_account, remove};

#[cfg(test)]
mod tests;
