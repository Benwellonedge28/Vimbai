//! A check's result as evidence, with what it covered. It speaks for that coverage only.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegrityBinding {
    pub run: String,
    pub check: String,
    pub covered: Vec<String>,
    pub passed: bool,
}

impl IntegrityBinding {
    pub fn speaks_for(&self, entry: &str) -> bool {
        self.passed && self.covered.iter().any(|one| one == entry)
    }
}
