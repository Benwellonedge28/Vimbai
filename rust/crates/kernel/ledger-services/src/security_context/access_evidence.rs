//! A record that someone was allowed to do something. It is history, not permission now.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessRecord {
    pub user: String,
    pub action: String,
    pub resource: String,
    pub at: String,
}
