//! The segments belonging to one component.

use super::descriptor::SegmentDescriptor;

pub fn of<'a>(segments: &'a [SegmentDescriptor], component: &str) -> Vec<&'a SegmentDescriptor> {
    segments
        .iter()
        .filter(|segment| segment.component == component)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::segments::descriptor::Kind;

    #[test]
    fn segments_are_grouped_by_component() {
        let one = SegmentDescriptor::describe("ledger.records", Kind::Records, "ledger", b"x", 8)
            .unwrap();
        let two =
            SegmentDescriptor::describe("documents.binary.r", Kind::Binary, "documents", b"y", 8)
                .unwrap();
        assert_eq!(of(&[one, two], "ledger").len(), 1);
    }
}
