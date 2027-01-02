//! Recognising a container's format is not reading it. A newer format is recognised as a Book container and refused,
//! with no records given out.

use vimbai_books::container::compatibility::version_detection::detect;
use vimbai_books::container::reader::opening;

#[test]
fn recognition_is_not_a_full_read() {
    let mut header = b"VBOOK\0".to_vec();
    header.extend([2, 0, 0, 0]);
    assert_eq!(detect(&header).unwrap().major, 2);
    let mut whole = header.clone();
    whole.extend(vimbai_books::container::integrity::container_integrity::trailer_for(&header));
    assert!(opening::open(&whole).is_err());
}
