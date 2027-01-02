//! What a selective restore leaves out that the chosen components refer to, such as the type history or accounts a
//! document points at. Those are named, and the restore is marked partial.

pub fn omitted<'a>(chosen: &[&str], needs: &[(&'a str, &'a str)]) -> Vec<&'a str> {
    let mut missing: Vec<&str> = needs
        .iter()
        .filter(|(from, need)| chosen.contains(from) && !chosen.contains(need))
        .map(|(_, need)| *need)
        .collect();
    missing.sort_unstable();
    missing.dedup();
    missing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_needed_component_left_out_is_named() {
        assert_eq!(
            omitted(&["documents"], &[("documents", "ledger")]),
            ["ledger"]
        );
        assert!(omitted(&["documents", "ledger"], &[("documents", "ledger")]).is_empty());
    }
}
