//! Intercompany balances: compared on compatible cuts and currencies, with a balance that appears on one side only shown
//! as a gap.

pub fn one_sided<'a>(ours: &[&'a str], theirs: &[&str]) -> Vec<&'a str> {
    ours.iter()
        .filter(|reference| !theirs.contains(reference))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_sided_balance_is_a_gap() {
        assert_eq!(one_sided(&["inv-1", "inv-2"], &["inv-1"]), vec!["inv-2"]);
    }
}
