//! A side undone by its own compensating entry, with its receipt. The first commit is not rewritten.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compensation {
    pub side: String,
    pub entry: String,
    pub receipt: String,
}
