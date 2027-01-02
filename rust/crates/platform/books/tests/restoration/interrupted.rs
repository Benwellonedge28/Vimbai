//! A restore that got component A back and was interrupted before B keeps its own id, A, and B pending; it is not a new
//! complete restore.

use vimbai_books::recovery::interrupted_restoration::found;

#[test]
fn an_interrupted_restore_resumes_where_it_stopped() {
    let restore = found("restore-R", 1, 2);
    assert!(!restore.finished());
    assert_eq!(restore.resume_from(), 1);
    assert_eq!(restore.operation, "restore-R");
}
