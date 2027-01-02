//! What is kept only for older callers, what replaces it and since when. Nothing here is removed until every caller has moved and the
//! owner agrees.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deprecated {
    pub item: &'static str,
    pub since: &'static str,
    pub replacement: &'static str,
}

pub const DEPRECATED: [Deprecated; 3] = [
    Deprecated {
        item: "double_entry::validate_money_lines",
        since: "2027-01-01",
        replacement: "invariants::double_entry::check_double_entry",
    },
    Deprecated {
        item: "hash_chain::compute_entry_hash for new entries",
        since: "2027-01-01",
        replacement: "integrity::hash_chains::stored_journal::admit_stored",
    },
    Deprecated {
        item: "reversal::check_exact_reversal",
        since: "2027-01-01",
        replacement: "corrections::reversal::check_full_reversal",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_deprecated_item_names_its_replacement_and_date() {
        for one in DEPRECATED {
            assert!(!one.replacement.is_empty());
            assert_eq!(one.since.len(), 10);
        }
    }
}
