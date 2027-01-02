//! Who might look at a finding and what they might do. Naming it is not doing or approving it.

pub fn for_family(family: &str) -> &'static str {
    match family {
        "duplicate_movements" => "review the entries and reverse the one posted twice",
        "balance_discrepancies" => "review the entry; the ledger should not have accepted it",
        "stale_projections" => "rebuild the kept figures from the journal",
        _ => "review the records named",
    }
}
