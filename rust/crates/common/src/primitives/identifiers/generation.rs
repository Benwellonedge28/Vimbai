//! Making a new key.

use super::Namespace;
use crate::cryptography::hashing::sha256;
use crate::encoding::canonical::write_record;
use crate::errors::{CommonError, ValidationError};
use crate::foundation::{Name, SemanticEdition};
use crate::primitives::values::Presence;
use crate::validation::WorkBudget;

/// Where randomness comes from. The program supplies one that asks the operating system; a test supplies fixed bytes.
///
/// A clock, a counter or a device name is not a source: two devices working offline could then make the same key.
pub trait RandomSource {
    /// Fill all of `bytes`, or fail. There is no fallback to something weaker.
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), CommonError>;
}

/// The random numbers of the operating system, which nobody can work out from the time or from earlier ones. The owner approved
/// this source on 2026-12-27.
pub struct SystemRandom;

impl RandomSource for SystemRandom {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), CommonError> {
        getrandom::getrandom(bytes).map_err(|_| ValidationError::Unverified.into())
    }
}

/// So many random bytes from the operating system, as hexadecimal digits, two for each byte.
///
/// # Panics
///
/// When the operating system has no randomness to give. There is nothing safe to go on with.
pub fn random_hex(bytes: usize) -> String {
    let mut drawn = vec![0_u8; bytes];
    SystemRandom
        .fill(&mut drawn)
        .expect("the operating system provides randomness");
    drawn.iter().map(|byte| format!("{byte:02x}")).collect()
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

/// The key that `content` always has in `namespace`, on every device: 64 hexadecimal digits. The same content elsewhere has another.
///
/// Anyone who knows the content can work the key out, so it does not keep the content secret.
pub fn derived_key(
    namespace: &Namespace,
    content: &[u8],
    budget: &mut WorkBudget,
) -> Result<String, CommonError> {
    let meaning = SemanticEdition::new(Name::new("common.derived_key")?, 1)?;
    let scope = match namespace.scope() {
        Some(scope) => Presence::Present(scope.as_bytes()),
        None => Presence::Absent,
    };
    let fields = vec![
        (
            "kind",
            Presence::Present(namespace.kind().as_str().as_bytes()),
        ),
        ("scope", scope),
        ("content", Presence::Present(content)),
    ];
    Ok(sha256(&write_record(&meaning, fields, budget)?).hex())
}

#[cfg(test)]
mod tests {
    use super::super::{read_key, Spelling};
    use super::*;
    use crate::validation::WorkCost;

    #[test]
    fn the_operating_system_never_gives_the_same_numbers_twice() {
        let drawn: std::collections::HashSet<String> = (0..1000).map(|_| random_hex(16)).collect();
        assert_eq!(drawn.len(), 1000);
        assert!(drawn.iter().all(|one| one.len() == 32));
        let key = random_key(&mut SystemRandom).expect("a key");
        assert_eq!(read_key(&key, Spelling::Uuid).as_deref(), Ok(key.as_str()));
    }

    #[test]
    fn the_same_content_has_one_key_in_each_place() {
        let kind = || Name::new("import").expect("a name");
        let key = |namespace: &Namespace, content: &str| {
            let mut budget = WorkBudget::new(WorkCost {
                work: 1000,
                bytes: 1000,
            });
            derived_key(namespace, content.as_bytes(), &mut budget).expect("a key")
        };
        let one = Namespace::within(kind(), "book-1").expect("a namespace");
        let two = Namespace::within(kind(), "book-2").expect("a namespace");
        let everywhere = Namespace::everywhere(kind());
        // fixed for good: keys that are stored somewhere must keep coming out the same
        assert_eq!(
            key(&one, "row 7"),
            "6417851b0396d60d3d403b645b279c5adcf237d19afe4a18a432c791497f0361"
        );
        for (namespace, content) in [(&two, "row 7"), (&everywhere, "row 7"), (&one, "row 8")] {
            assert_ne!(key(namespace, content), key(&one, "row 7"));
        }
    }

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
