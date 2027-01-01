//! Changes that touch the same record must be ordered one after the other; changes to different records may run together. The kernel
//! states which pairs need ordering; the store enforces it.

use std::collections::BTreeSet;

pub fn must_order(
    writes_a: &BTreeSet<String>,
    writes_b: &BTreeSet<String>,
    reads_a: &BTreeSet<String>,
    reads_b: &BTreeSet<String>,
) -> bool {
    !writes_a.is_disjoint(writes_b)
        || !writes_a.is_disjoint(reads_b)
        || !writes_b.is_disjoint(reads_a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_postings_to_one_book_tip_are_ordered_and_two_books_are_not() {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        assert!(must_order(
            &set(&["tip:b1"]),
            &set(&["tip:b1"]),
            &set(&[]),
            &set(&[])
        ));
        assert!(!must_order(
            &set(&["tip:b1"]),
            &set(&["tip:b2"]),
            &set(&[]),
            &set(&[])
        ));
        assert!(must_order(
            &set(&["period:b1"]),
            &set(&["tip:b1"]),
            &set(&[]),
            &set(&["period:b1"])
        ));
    }
}
