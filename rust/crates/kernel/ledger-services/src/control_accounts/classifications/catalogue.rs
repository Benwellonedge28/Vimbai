//! The catalogue edition in use. A word retired from a later edition still reads back with its meaning on older records.

pub const EDITION: u64 = 1;

/// The control account kinds the service reconciles.
pub const CONTROL_TYPES: [&str; 4] = [
    "sales_ledger",
    "purchases_ledger",
    "bills_receivable",
    "bills_payable",
];

/// The kinds of break it records.
pub const ERROR_TYPES: [&str; 7] = [
    "duplicate_entry",
    "posting_error",
    "missing_entry",
    "amount_mismatch",
    "timing_difference",
    "transfer_error",
    "rounding_error",
];
