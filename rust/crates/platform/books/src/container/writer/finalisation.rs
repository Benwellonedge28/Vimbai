//! Finishing a container: the digest of everything written goes at the end. Nothing is added after it.

use crate::container::integrity::container_integrity;

pub fn finish(mut body: Vec<u8>) -> Vec<u8> {
    let trailer = container_integrity::trailer_for(&body);
    body.extend(trailer);
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_closes_the_container() {
        let whole = finish(b"body".to_vec());
        assert_eq!(container_integrity::check(&whole).unwrap(), b"body");
    }
}
