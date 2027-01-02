//! Completeness: which required evidence is present and which is missing, by range. A figure always states the scope it
//! covers; balancing debits and credits does not make a report complete.

#[derive(Debug, PartialEq, Eq)]
pub struct Completeness {
    pub scope: String,
    pub missing: Vec<String>,
}

impl Completeness {
    pub fn complete(&self) -> bool {
        self.missing.is_empty()
    }
}

pub fn check(scope: &str, required: &[&str], present: &[&str]) -> Completeness {
    Completeness {
        scope: scope.to_owned(),
        missing: required
            .iter()
            .filter(|entry| !present.contains(entry))
            .map(|entry| (*entry).to_owned())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_required_entry_is_named() {
        let result = check("book-b/2027-01", &["je-1", "je-2"], &["je-1"]);
        assert!(!result.complete());
        assert_eq!(result.missing, vec!["je-2".to_string()]);
    }
}
