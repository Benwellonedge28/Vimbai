//! Canonical content digests that are safe to compare across policy boundaries.

use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct RevisionId<'a>(&'a str);

impl<'a> RevisionId<'a> {
    pub(crate) fn parse(value: &'a str) -> Result<Self, StoreError> {
        if value.len() != 64
            || !value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(refused("invalid authority revision digest"));
        }
        Ok(Self(value))
    }

    pub(crate) fn as_str(self) -> &'a str {
        self.0
    }
}
