//! A correction by its own id, its kind and the entry it corrects. A retry carries the same id.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorrectionKind {
    Reversal,
    Adjustment,
    Reclassification,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectionRef {
    pub id: String,
    pub kind: CorrectionKind,
    pub original: String,
}
