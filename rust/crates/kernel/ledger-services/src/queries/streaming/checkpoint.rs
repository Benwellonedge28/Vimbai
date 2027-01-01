//! The last row a consumer took, kept with what it made of it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub through: (String, String, u32),
    pub output: String,
}
