//! Streaming 501 rows, stopped at 500 and resumed: the transfer resumes at the first chunk it lacks, and the rejoined
//! rows are the originals, owner for owner.

use vimbai_books::container::chunking::sequence::{cut, join};
use vimbai_books::container::serialization::records;
use vimbai_books::container::streaming::resumable::resume_from;

use crate::support::*;

#[test]
fn a_resumed_stream_is_the_original_stream() {
    let rows = journal("b", "rudo", 501);
    let bytes = records::write(&rows).unwrap();
    let chunks = cut("ledger", &bytes, 512).unwrap();
    let expected: Vec<String> = chunks.iter().map(|chunk| chunk.sha256.clone()).collect();
    let stopped_at = chunks.len() - 2;
    let received = chunks[..stopped_at].to_vec();
    assert_eq!(resume_from(&received, &expected), stopped_at);
    let mut resumed = received;
    resumed.extend_from_slice(&chunks[stopped_at..]);
    assert_eq!(records::read(&join(&resumed).unwrap()).unwrap(), rows);
}
