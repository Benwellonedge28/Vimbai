//! A shared transaction and each side's own operation id.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedTransaction {
    pub id: String,
    pub sides: Vec<(String, String)>,
}
