//! What holding a set of records costs: how many there are and how many bytes they take, measured separately.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionCost {
    pub records: u64,
    pub bytes: u64,
}

pub fn collection_cost<T: AsRef<[u8]>>(records: &[T]) -> CollectionCost {
    CollectionCost {
        records: records.len() as u64,
        bytes: records.iter().map(|one| one.as_ref().len() as u64).sum(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sets_of_three_with_different_lengths_report_different_sizes() {
        let short = collection_cost(&["a", "b", "c"]);
        let long = collection_cost(&["aaaa", "bbbb", "cccc"]);
        assert_eq!(short.records, long.records);
        assert_eq!((short.bytes, long.bytes), (3, 12));
    }
}
