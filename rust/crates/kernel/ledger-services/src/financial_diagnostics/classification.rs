//! The families of finding, in one edition. A family's name says what was seen, not whether it matters.

pub const EDITION: u64 = 1;

pub const FAMILIES: [&str; 8] = [
    "balance_discrepancies",
    "correction_anomalies",
    "duplicate_movements",
    "incomplete_history",
    "missing_references",
    "orphaned_records",
    "sequence_anomalies",
    "stale_projections",
];
