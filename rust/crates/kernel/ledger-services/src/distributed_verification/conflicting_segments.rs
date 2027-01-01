//! The same position holding different records in two copies. Both are named; neither is chosen.

pub fn conflicts(one: &[(u64, String)], two: &[(u64, String)]) -> Vec<u64> {
    one.iter()
        .filter(|(position, digest)| {
            two.iter()
                .any(|(other, theirs)| other == position && theirs != digest)
        })
        .map(|(position, _)| *position)
        .collect()
}
