//! How the parts of a container are encoded: the manifest as canonical JSON, segment bytes as they are, numbers in
//! little-endian. Decimals stay text so no amount is ever rounded through a binary fraction.

use crate::errors::BookError;

pub fn u32_le(value: usize) -> Result<[u8; 4], BookError> {
    u32::try_from(value).map(u32::to_le_bytes).map_err(|_| {
        BookError::BudgetExceeded("A container part is larger than the format allows.".into())
    })
}

pub fn read_u32_le(bytes: &[u8]) -> Result<usize, BookError> {
    let array: [u8; 4] = bytes
        .get(..4)
        .and_then(|head| head.try_into().ok())
        .ok_or_else(|| {
            BookError::InvalidDescriptor("The container ends where a length was expected.".into())
        })?;
    usize::try_from(u32::from_le_bytes(array))
        .map_err(|_| BookError::BudgetExceeded("A length does not fit here.".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_round_trip_and_a_short_read_is_refused() {
        let bytes = u32_le(70_000).unwrap();
        assert_eq!(read_u32_le(&bytes).unwrap(), 70_000);
        assert!(read_u32_le(&bytes[..2]).is_err());
    }
}
