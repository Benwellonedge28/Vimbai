//! A view by its name, edition, cut and selection, so a later read cannot give an earlier view a new grade.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewRef {
    pub name: String,
    pub edition: u64,
    pub cut: u64,
    pub selection: String,
}
