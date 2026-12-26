//! Making a new key.

use crate::errors::{CommonError, ValidationError};

/// Where randomness comes from. The program supplies one that asks the operating system; a test supplies fixed bytes.
///
/// A clock, a counter or a device name is not a source: two devices working offline could then make the same key.
pub trait RandomSource {
    /// Fill all of `bytes`, or fail. There is no fallback to something weaker.
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), CommonError>;
}

/// A new version 4 UUID, in lower case. Uniqueness is very likely, not certain: the store still has to refuse a key it has.
pub fn random_key(source: &mut impl RandomSource) -> Result<String, CommonError> {
    let mut bytes = [0_u8; 16];
    source.fill(&mut bytes)?;
    // a source that says it worked but wrote nothing would give everybody the same key
    if bytes == [0; 16] {
        return Err(ValidationError::Unverified.into());
    }
    let number = u128::from_be_bytes(bytes);
    // version 4 and the usual variant
    let number = number & !(0xf << 76) | (0x4 << 76);
    let number = number & !(0x3 << 62) | (0x2 << 62);
    let hex = format!("{number:032x}");
    Ok([
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-"))
}

#[cfg(test)]
mod tests {
    use super::super::{read_key, Spelling};
    use super::*;

    struct Fixed(u8);

    impl RandomSource for Fixed {
        fn fill(&mut self, bytes: &mut [u8]) -> Result<(), CommonError> {
            bytes.fill(self.0);
            Ok(())
        }
    }

    struct Broken;

    impl RandomSource for Broken {
        fn fill(&mut self, _: &mut [u8]) -> Result<(), CommonError> {
            Err(ValidationError::Unverified.into())
        }
    }

    #[test]
    fn a_key_is_the_bytes_given_with_the_version_marked() {
        let key = random_key(&mut Fixed(0xff)).expect("a key");
        assert_eq!(key, "ffffffff-ffff-4fff-bfff-ffffffffffff");
        assert_eq!(read_key(&key, Spelling::Uuid), Ok(key));
        let low = random_key(&mut Fixed(0x01)).expect("a key");
        assert_eq!(low, "01010101-0101-4101-8101-010101010101");
    }

    #[test]
    fn no_randomness_means_no_key() {
        assert!(random_key(&mut Broken).is_err());
        assert!(random_key(&mut Fixed(0)).is_err());
    }
}
