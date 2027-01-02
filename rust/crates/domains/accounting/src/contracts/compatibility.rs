//! Compatibility: earlier contract versions stay readable. A version that is not supported is refused as unsupported, not
//! as unavailable or denied.

use super::Refusal;

pub fn accept(version: u32, supported: &[u32]) -> Result<u32, Refusal> {
    if supported.contains(&version) {
        Ok(version)
    } else {
        Err(Refusal::Unsupported { version })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_versions_still_read() {
        assert_eq!(accept(1, &[1, 2]).unwrap(), 1);
        assert_eq!(
            accept(3, &[1, 2]).unwrap_err(),
            Refusal::Unsupported { version: 3 }
        );
    }
}
