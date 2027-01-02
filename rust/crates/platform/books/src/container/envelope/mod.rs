//! The envelope around a protected container: a header anyone can read, metadata bound to the protected content, the
//! offsets of each part, and the key slots. The envelope describes protection; it makes no key and grants no access.

pub mod authenticated_metadata;
pub mod header;
pub mod key_slots;
pub mod offsets;
pub mod public_metadata;
pub mod validation;
