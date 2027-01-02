//! Checking content: every segment extracts and matches its digest, chunk by chunk.

use super::Check;
use crate::container::reader::{extraction, opening};

pub fn check(container: &[u8]) -> Check {
    let result =
        opening::open(container).and_then(|opened| extraction::extract(&opened).map(|_| ()));
    Check::from(
        "content",
        result.map_err(|error| error.message().to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn altered_content_fails() {
        let (_, bytes) = sample_container();
        assert!(check(&bytes).passed);
        let mut altered = bytes.clone();
        let at = altered.len() - 70;
        altered[at] ^= 1;
        assert!(!check(&altered).passed);
    }
}
