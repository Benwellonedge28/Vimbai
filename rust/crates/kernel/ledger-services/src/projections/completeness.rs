//! A projection is complete only when every partition it should have has no gap.

pub fn complete(partitions_expected: &[&str], watermarks: &[(&str, u64)], head: u64) -> bool {
    partitions_expected.iter().all(|partition| {
        watermarks
            .iter()
            .any(|(name, mark)| name == partition && *mark >= head)
    })
}
