//! Two versions of the same record, both kept. For a financial fact the later write does not simply win.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub record: String,
    pub local: String,
    pub remote: String,
}
