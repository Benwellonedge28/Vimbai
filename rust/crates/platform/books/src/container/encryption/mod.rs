//! Protecting a container's chunks. Books holds no cipher of its own: each chunk is sealed and opened by the designated
//! protection provider, bound to the package, its edition and the chunk's place. A chunk without a qualified answer
//! leaves the whole package unqualified, however complete it otherwise is.

pub mod authenticated_data;
pub mod chunk_decryption;
pub mod chunk_encryption;
pub mod context;
pub mod profiles;
pub mod provider;
pub mod validation;
