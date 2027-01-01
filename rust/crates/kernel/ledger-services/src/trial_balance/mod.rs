//! Trial balances: opening, movement and closing, over a whole Book or a part of it, as of now or as recorded on an earlier day. The
//! columns are added exactly, in each currency, and a trial balance is called balanced only over the whole Book, by the ledger kernel's
//! rule; a part of a Book is said to be a part and is not judged.

pub mod account_rows;
pub mod adjusted_trial_balance;
pub mod builder;
pub mod closing_trial_balance;
pub mod completeness;
pub mod dimension_trial_balance;
pub mod discrepancy;
pub mod historical_trial_balance;
pub mod movement_trial_balance;
pub mod opening_trial_balance;
pub mod request;
pub mod result;
pub mod snapshot_binding;
pub mod verification;

pub use builder::build;
pub use request::TrialBalanceRequest;
pub use result::TrialBalanceResult;
