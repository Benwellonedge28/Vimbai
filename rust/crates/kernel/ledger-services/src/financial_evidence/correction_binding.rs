//! A correction and its original, each with its own id and kind, in the order they were recorded.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectionBinding {
    pub original: String,
    pub correction: String,
    pub kind: String,
}
