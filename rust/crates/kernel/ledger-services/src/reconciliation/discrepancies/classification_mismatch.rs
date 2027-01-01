//! Two rows placed under different classifications, each source's own label kept.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassificationMismatch {
    pub scheme_edition: u64,
    pub left: String,
    pub right: String,
}

pub fn of(scheme_edition: u64, left: &str, right: &str) -> Option<ClassificationMismatch> {
    (left != right).then(|| ClassificationMismatch {
        scheme_edition,
        left: left.to_owned(),
        right: right.to_owned(),
    })
}
