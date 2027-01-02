//! Protection against downgrades: a container in an older format than the one now required is reported as older, and
//! is not qualified under today's requirement.

use crate::container::format::version::Version;

pub fn qualifies(container: Version, required: Version) -> bool {
    container.major == required.major && container >= required
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_format_does_not_qualify_under_a_newer_requirement() {
        let required = Version { major: 1, minor: 2 };
        assert!(qualifies(Version { major: 1, minor: 3 }, required));
        assert!(!qualifies(Version { major: 1, minor: 0 }, required));
    }
}
