//! The records as known at a position in the stream: only those recorded by then. Later records are not in it.

pub fn known_at<T>(records: &[(u64, T)], position: u64) -> Vec<&T> {
    records
        .iter()
        .filter(|(at, _)| *at <= position)
        .map(|(_, one)| one)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_made_after_the_cut_is_not_in_the_view() {
        let records = [(1, "a"), (5, "b"), (9, "c")];
        assert_eq!(known_at(&records, 5), vec![&"a", &"b"]);
    }
}
