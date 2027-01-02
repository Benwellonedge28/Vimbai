//! Where the next page starts: after a row's key, for the same query at the same cut. A cursor from another query is refused.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub query: String,
    pub cut: u64,
    pub after: (String, String, u32),
}

impl Cursor {
    pub fn for_query(&self, query: &str, cut: u64) -> Result<(), ServiceError> {
        if self.query != query || self.cut != cut {
            return Err(ServiceError::Refused(
                "this page marker is for another query".into(),
            ));
        }
        Ok(())
    }
}
