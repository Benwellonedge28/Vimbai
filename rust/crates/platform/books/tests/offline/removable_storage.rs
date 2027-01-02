//! Storage that is plugged in is known to be there; a package on it with no report is still unknown.

use vimbai_books::backup::destinations::external::backup_proven;
use vimbai_books::portability::transfer::external_storage::{known_recoverable, Stored};

#[test]
fn a_drive_being_there_says_nothing_about_the_package() {
    assert!(!backup_proven(true, false));
    assert!(!known_recoverable(&Stored {
        reference: "usb:1".into(),
        edition: 1,
        complete: false,
        recovery_tested: false
    }));
}
