//! A request to read the journal: the scope, the filters, the cut it is read at and the grade it asks for. Two requests for the same
//! entries at two cuts are two requests.

use crate::foundation::{Grade, ServiceScope};
use crate::journal_read::filters::Filters;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalReadRequest {
    pub scope: ServiceScope,
    pub filters: Filters,
    pub cut: Option<u64>,
    pub grade: Grade,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_selector_at_two_cuts_is_two_requests() {
        let scope = ServiceScope::book("t", "b").unwrap();
        let filters = Filters {
            account: Some("J".into()),
            ..Filters::default()
        };
        let one = JournalReadRequest {
            scope: scope.clone(),
            filters: filters.clone(),
            cut: Some(1),
            grade: Grade::Complete,
        };
        let two = JournalReadRequest {
            cut: Some(2),
            ..one.clone()
        };
        assert_ne!(one, two);
    }
}
