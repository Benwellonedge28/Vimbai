//! Reading a long history in segments, keeping the last segment verified so a stopped read resumes after it.

use crate::history::history_segment::Segment;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stream {
    pub last_verified: Option<Segment>,
}

impl Stream {
    pub fn accept(&mut self, segment: Segment) -> bool {
        let follows = self
            .last_verified
            .as_ref()
            .is_none_or(|earlier| segment.follows(earlier));
        if follows {
            self.last_verified = Some(segment);
        }
        follows
    }
}
