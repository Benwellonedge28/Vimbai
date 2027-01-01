//! A read, described whole so it can be made again: the scope, the filters, the order and the schema. Two reads with the same
//! description read the same thing.

use crate::foundation::ServiceScope;
use crate::journal_read::filters::Filters;

pub const SCHEMA: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReadDescriptor {
    pub tenant: String,
    pub book: String,
    pub filters: Filters,
    pub order: &'static str,
    pub schema: u32,
}

impl ReadDescriptor {
    pub fn of(scope: &ServiceScope, filters: Filters) -> Self {
        Self {
            tenant: scope.tenant.clone(),
            book: scope.book.as_str().to_owned(),
            filters,
            order: "recorded,id;line",
            schema: SCHEMA,
        }
    }

    /// A short stamp of the description, for a cursor to carry.
    pub fn stamp(&self) -> String {
        let text = format!(
            "{}|{}|{}|{}|{}",
            self.tenant,
            self.book,
            self.filters.written(),
            self.order,
            self.schema
        );
        vimbai_common::cryptography::hashing::sha256(text.as_bytes()).hex()[..16].to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_read_gives_the_same_stamp_and_another_filter_another() {
        let scope = ServiceScope::book("t", "b").unwrap();
        let one = ReadDescriptor::of(&scope, Filters::default());
        assert_eq!(
            one.stamp(),
            ReadDescriptor::of(&scope, Filters::default()).stamp()
        );
        let narrowed = ReadDescriptor::of(
            &scope,
            Filters {
                account: Some("1000".into()),
                ..Filters::default()
            },
        );
        assert_ne!(one.stamp(), narrowed.stamp());
    }
}
