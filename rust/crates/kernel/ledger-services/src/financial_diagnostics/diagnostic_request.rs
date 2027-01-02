//! A diagnosis asked for: which families, at which cut.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticRequest {
    pub families: Vec<&'static str>,
    pub cut: u64,
}
