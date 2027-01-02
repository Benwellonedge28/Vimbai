//! The identities the kernel names, each of its own kind, so an account and a Book with the same text are never one thing.

use std::fmt;

use crate::foundation::errors::LedgerError;

macro_rules! identifier {
    ($name:ident, $kind:literal, $what:literal) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Text with no leading or trailing space and no control character.
            pub fn new(text: &str) -> Result<Self, LedgerError> {
                if text.is_empty() || text.trim() != text || text.chars().any(char::is_control) {
                    return Err(LedgerError::Unreadable {
                        what: $what,
                        said: text.to_owned(),
                    });
                }
                Ok(Self(text.to_owned()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// The kind, written into canonical bytes beside the text.
            pub const KIND: u8 = $kind;
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

identifier!(BookId, 1, "a Book");
identifier!(OrganisationId, 2, "an organisation");
identifier!(AccountId, 3, "an account");
identifier!(EntryId, 4, "an entry");
identifier!(LineId, 5, "a line");
identifier!(OperationId, 6, "an operation");
