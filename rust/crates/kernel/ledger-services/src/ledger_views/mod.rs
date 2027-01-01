//! Views of the ledger made from queries and statements: a general ledger, an account statement, balances, a trial balance, and the
//! rest. A view is read from the journal and never stands in for it; each carries the grade it was read at beside the grade asked.

pub mod account_statement_view;
pub mod balance_view;
pub mod comparative_view;
pub mod completeness;
pub mod currency_view;
pub mod dimension_view;
pub mod general_ledger_view;
pub mod historical_view;
pub mod integrity_view;
pub mod journal_view;
pub mod movement_view;
pub mod provenance_view;
pub mod reconciliation_view;
pub mod subsidiary_view;
pub mod trial_balance_view;
pub mod view_definition;
pub mod view_reference;
pub mod view_request;
pub mod view_result;

pub use view_result::ViewResult;
