//! A finding: its family, the records it concerns, what was seen, and, kept apart, what might explain it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub family: &'static str,
    pub records: Vec<String>,
    pub seen: String,
    pub explanation: Option<String>,
}

impl Finding {
    pub fn seen(family: &'static str, records: Vec<String>, seen: String) -> Self {
        Self {
            family,
            records,
            seen,
            explanation: None,
        }
    }
}
