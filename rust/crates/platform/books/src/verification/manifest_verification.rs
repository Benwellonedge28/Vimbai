//! Checking the manifest: it opens, it is canonical and it passes its own validation.

use super::Check;
use crate::container::reader::opening;

pub fn check(container: &[u8]) -> Check {
    Check::from(
        "manifest",
        opening::open(container)
            .map(|_| ())
            .map_err(|error| error.message().to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn a_written_manifest_verifies() {
        let (_, bytes) = sample_container();
        assert!(check(&bytes).passed);
    }
}
