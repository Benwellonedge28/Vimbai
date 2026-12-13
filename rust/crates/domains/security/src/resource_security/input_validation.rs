//! Bound and validate encoded query input before form decoding can replace malformed bytes.

use std::str;

use vimbai_store::{read::refused, StoreError};

use super::budgets::ByteBudget;

pub fn require_encoded_query(query: &str, budget: ByteBudget) -> Result<(), StoreError> {
    if !budget.contains(query.len()) {
        return Err(refused(
            "protected query exceeds the configured byte budget",
        ));
    }
    let malformed = || refused("protected query has invalid encoding");
    let mut decoded = Vec::with_capacity(query.len());
    let mut bytes = query.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = bytes.next().and_then(hex_digit).ok_or_else(malformed)?;
            let low = bytes.next().and_then(hex_digit).ok_or_else(malformed)?;
            decoded.push((high << 4) | low);
        } else {
            decoded.push(byte);
        }
    }
    let decoded = str::from_utf8(&decoded).map_err(|_| malformed())?;
    if decoded.chars().any(char::is_control) {
        return Err(malformed());
    }
    Ok(())
}

fn hex_digit(byte: u8) -> Option<u8> {
    char::from(byte).to_digit(16).map(|digit| digit as u8)
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use super::*;

    #[test]
    fn validates_percent_triplets_and_rejects_malformed_utf8_and_controls() {
        let budget = ByteBudget::new(NonZeroUsize::new(16).unwrap());
        assert!(require_encoded_query("q=%C3%A9", budget).is_ok());
        for query in ["q=%", "q=%G0", "q=%80", "q=%0A", "q=12345678901234567"] {
            assert!(require_encoded_query(query, budget).is_err(), "{query}");
        }
    }
}
