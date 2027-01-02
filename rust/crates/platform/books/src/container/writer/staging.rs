//! The segments staged for a container, with their bytes, before anything is written.

use std::collections::BTreeMap;

use crate::container::segments::descriptor::SegmentDescriptor;
use crate::errors::BookError;

#[derive(Clone, Debug, Default)]
pub struct Staged {
    pub segments: Vec<SegmentDescriptor>,
    pub bytes: BTreeMap<String, Vec<u8>>,
}

impl Staged {
    pub fn add(&mut self, descriptor: SegmentDescriptor, bytes: Vec<u8>) -> Result<(), BookError> {
        if self.bytes.contains_key(&descriptor.id) {
            return Err(BookError::Conflict(format!(
                "Segment {} is already staged.",
                descriptor.id
            )));
        }
        self.bytes.insert(descriptor.id.clone(), bytes);
        self.segments.push(descriptor);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::segments::descriptor::Kind;

    #[test]
    fn a_segment_is_staged_once() {
        let mut staged = Staged::default();
        let descriptor = SegmentDescriptor::describe("s", Kind::Binary, "c", b"x", 8).unwrap();
        staged.add(descriptor.clone(), b"x".to_vec()).unwrap();
        assert!(staged.add(descriptor, b"x".to_vec()).is_err());
    }
}
