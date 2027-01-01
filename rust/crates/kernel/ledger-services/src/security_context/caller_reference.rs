//! Who is asking, and on whose behalf, by id. Never a credential.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    pub user: String,
    pub on_behalf_of: Option<String>,
}
