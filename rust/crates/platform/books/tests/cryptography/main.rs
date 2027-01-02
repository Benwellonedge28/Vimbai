#![forbid(unsafe_code)]
//! Books holds no cipher; these check that it asks the protection, key and signing owners for each answer and never
//! takes a missing or mismatched answer as a yes.

mod authenticated_encryption;
mod key_rotation;
mod key_wrapping;
mod signature_verification;
mod test_vectors;
