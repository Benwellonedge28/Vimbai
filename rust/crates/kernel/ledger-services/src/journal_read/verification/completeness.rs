//! A read's coverage named by member: what it expected and did not find, and what it found and did not expect.

pub use crate::journal_read::completeness::of_entries;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::completeness::Completeness;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn expected_a_and_b_observed_a_and_c() {
        let rows = [
            json!({"id": "A", "status": "posted", "created_at": "1", "lines": []}),
            json!({"id": "C", "status": "posted", "created_at": "2", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let report = of_entries(Some(&["A", "B"]), &journal.posted);
        assert_eq!(report.completeness, Completeness::Partial);
        assert_eq!(report.missing, vec!["B"]);
        assert_eq!(report.unexpected, vec!["C"]);
    }
}
