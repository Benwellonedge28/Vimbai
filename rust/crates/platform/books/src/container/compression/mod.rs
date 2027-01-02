//! Compression of a container's chunks. Only codecs from an approved library are used; this version has none approved
//! and stores chunks as they are, under the declared codec "stored". A codec this engine does not know is refused.

pub mod decoder;
pub mod encoder;
pub mod profiles;
pub mod resource_guards;
