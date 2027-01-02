//! Snapshot queries: every related piece of evidence is read at one qualified cut, and missing ranges or a stale snapshot
//! are shown.

pub fn read(snapshot_cut: u64, latest_cut: u64, missing_ranges: &[&str]) -> Result<u64, String> {
    if !missing_ranges.is_empty() {
        return Err(format!("Missing ranges: {}.", missing_ranges.join(", ")));
    }
    if snapshot_cut < latest_cut {
        return Err(format!(
            "The snapshot is at cut {snapshot_cut}; the ledger is at {latest_cut}."
        ));
    }
    Ok(snapshot_cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_or_partial_snapshots_say_so() {
        assert!(read(9, 9, &[]).is_ok());
        assert!(read(8, 9, &[]).is_err());
        assert!(read(9, 9, &["2027-01-10..12"]).is_err());
    }
}
