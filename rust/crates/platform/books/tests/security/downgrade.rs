//! A container in an older format than the one now required is reported as older and its content is not shown as
//! qualified.

use vimbai_books::container::format::version::Version;
use vimbai_books::security::downgrade_protection::qualifies;

#[test]
fn an_older_format_is_not_qualified() {
    assert!(!qualifies(
        Version { major: 1, minor: 0 },
        Version { major: 1, minor: 2 }
    ));
    assert!(!qualifies(
        Version { major: 1, minor: 9 },
        Version { major: 2, minor: 0 }
    ));
}
