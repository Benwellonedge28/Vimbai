//! The protection provider a container uses: the security owner's interface, never one built here. It seals and opens
//! chunk bytes with the data bound to them.

use crate::contracts::Outcome;

pub trait ChunkProtector {
    fn seal(&self, bound: &[u8], bytes: &[u8]) -> Outcome<Vec<u8>>;
    fn open(&self, bound: &[u8], sealed: &[u8]) -> Outcome<Vec<u8>>;
    /// The profile name the provider protects under.
    fn profile(&self) -> &str;
}

#[cfg(test)]
pub(crate) struct Fake;

#[cfg(test)]
impl ChunkProtector for Fake {
    // A test stand-in that only proves the wiring: the bound data is prefixed and checked. It is not protection.
    fn seal(&self, bound: &[u8], bytes: &[u8]) -> Outcome<Vec<u8>> {
        let mut out = vimbai_common::hash::sha256_hex(bound).into_bytes();
        out.extend(bytes.iter().map(|byte| byte ^ 0x5a));
        Outcome::Qualified(out)
    }
    fn open(&self, bound: &[u8], sealed: &[u8]) -> Outcome<Vec<u8>> {
        let tag = vimbai_common::hash::sha256_hex(bound).into_bytes();
        match sealed.strip_prefix(tag.as_slice()) {
            Some(rest) => Outcome::Qualified(rest.iter().map(|byte| byte ^ 0x5a).collect()),
            None => Outcome::Unqualified("The chunk does not belong here.".into()),
        }
    }
    fn profile(&self) -> &str {
        "test-only"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_in_refuses_a_chunk_from_elsewhere() {
        let sealed = Fake.seal(b"here", b"abc").qualified().cloned().unwrap();
        assert_eq!(
            Fake.open(b"here", &sealed).qualified().cloned().unwrap(),
            b"abc"
        );
        assert!(!Fake.open(b"there", &sealed).is_qualified());
    }
}
