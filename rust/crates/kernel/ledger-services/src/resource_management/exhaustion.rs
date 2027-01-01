//! Which limit a read reached and how far it got.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exhausted {
    Steps { after: usize },
    Bytes { after: usize },
    Rows { returned: usize },
}
