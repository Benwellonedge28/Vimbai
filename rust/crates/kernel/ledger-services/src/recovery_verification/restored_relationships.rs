//! Links between records the same at both ends in both copies.

pub fn differing(
    source: &[(String, String)],
    restored: &[(String, String)],
) -> Vec<(String, String)> {
    source
        .iter()
        .filter(|link| !restored.contains(link))
        .cloned()
        .collect()
}
