//! Digests.

use vimbai_common::cryptography::digest::read_digest;
use vimbai_common::cryptography::hashing::{digest_reader, sha256, verify_digest, StreamDigest};

use super::{budget, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let text = || case.text("text").repeat(case.number("times"));
    (|| match case.operation.as_str() {
        "sha256" => Ok(Some(sha256(text().as_bytes()).hex())),
        "sha256_read" => {
            let text = text();
            let digest = digest_reader(text.as_bytes(), case.number("length"), &mut budget())?;
            Ok(Some(digest.hex()))
        }
        "sha256_pieces" => {
            let mut digest = StreamDigest::expecting(case.number("length"));
            for piece in case.list("pieces") {
                digest.update(piece.as_bytes())?;
            }
            Ok(Some(digest.finish()?.hex()))
        }
        "verify" => {
            verify_digest(&read_digest(case.text("digest"))?, text().as_bytes())?;
            Ok(Some("the same".to_string()))
        }
        _ => Ok(None),
    })()
    .transpose()
}
