//! An export request: who asked, for which Book and which exact snapshot. Asking is not exporting.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportRequest {
    pub book: String,
    pub snapshot: String,
    pub requested_by: String,
}

pub fn is_complete(_request: &ExportRequest) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_only_intent() {
        assert!(!is_complete(&ExportRequest {
            book: "b".into(),
            snapshot: "s".into(),
            requested_by: "u".into()
        }));
    }
}
