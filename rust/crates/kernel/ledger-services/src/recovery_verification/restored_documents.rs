//! Documents in the copy at the same revision as the source.

pub fn differing(source: &[(String, u64)], restored: &[(String, u64)]) -> Vec<String> {
    source
        .iter()
        .filter(|document| !restored.contains(document))
        .map(|(id, _)| id.clone())
        .collect()
}
