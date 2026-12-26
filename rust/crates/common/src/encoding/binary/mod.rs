//! Bytes written as letters and digits. The bytes need not be text.

mod base64;
mod hexadecimal;

pub use base64::{decode_base64, encode_base64, Base64};
pub use hexadecimal::{decode_hex, encode_hex, HexCase};
