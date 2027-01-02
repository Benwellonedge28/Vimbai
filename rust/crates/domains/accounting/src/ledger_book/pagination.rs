//! Pagination: the selection, cut, sort order and continuation are pinned. Pages read at different cuts are never merged.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Continuation {
    pub cut: u64,
    pub sort: String,
    pub after: String,
}

pub fn next(continuation: &Continuation, current_cut: u64, sort: &str) -> Result<(), String> {
    if continuation.cut != current_cut || continuation.sort != sort {
        return Err("The listing changed since the first page; start again.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_from_different_cuts_are_not_merged() {
        let continuation = Continuation {
            cut: 7,
            sort: "date,id".into(),
            after: "je-40".into(),
        };
        assert!(next(&continuation, 7, "date,id").is_ok());
        assert!(next(&continuation, 8, "date,id").is_err());
    }
}
