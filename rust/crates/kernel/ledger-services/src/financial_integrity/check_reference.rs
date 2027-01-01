//! A check in one run: its kind, the rule edition and the run it belongs to, so a second run keeps its own findings.

use crate::financial_integrity::check_catalogue::Check;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckRef {
    pub check: Check,
    pub edition: u64,
    pub run: String,
}

impl CheckRef {
    pub fn written(&self) -> String {
        format!("{}/{}@{}", self.run, self.check.word(), self.edition)
    }
}
