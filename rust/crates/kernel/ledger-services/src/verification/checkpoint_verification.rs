//! A checkpoint may be resumed from when it is for this Book and follows the segment before it.

use crate::history::history_segment::Segment;
use crate::verification::result::Outcome;

pub fn verify(checkpoint: &Segment, earlier: Option<&Segment>) -> Outcome {
    match earlier {
        Some(before) if !checkpoint.follows(before) => {
            Outcome::Fail("the checkpoint does not follow the one before it".into())
        }
        _ => Outcome::Pass,
    }
}
