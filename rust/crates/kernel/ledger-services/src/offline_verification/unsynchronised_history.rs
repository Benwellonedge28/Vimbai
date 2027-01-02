//! Work not yet sent, in the order it was made, marked as waiting.

pub fn waiting(operations: &[(u64, String)]) -> Vec<String> {
    let mut sorted = operations.to_vec();
    sorted.sort();
    sorted.into_iter().map(|(_, id)| id).collect()
}
