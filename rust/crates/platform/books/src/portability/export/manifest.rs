//! The manifest of an export, built from the Book's snapshot and the chosen components, in the container's own form.

use crate::container::manifest::book_manifest::BookManifest;
use crate::container::manifest::component_manifest::ComponentEntry;
use crate::container::manifest::Manifest;
use crate::container::segments::descriptor::SegmentDescriptor;

pub fn build(
    book: BookManifest,
    chosen: &[(String, u32)],
    segments: Vec<SegmentDescriptor>,
) -> Manifest {
    let components = chosen
        .iter()
        .map(|(id, version)| ComponentEntry {
            id: id.clone(),
            schema_version: *version,
        })
        .collect();
    let kept: Vec<SegmentDescriptor> = segments
        .into_iter()
        .filter(|segment| chosen.iter().any(|(id, _)| *id == segment.component))
        .collect();
    Manifest::new(book, components, vec![], kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::manifest::book_manifest::sample;
    use crate::container::segments::descriptor::Kind;

    #[test]
    fn only_chosen_components_go_in() {
        let ledger =
            SegmentDescriptor::describe("ledger.records", Kind::Records, "ledger", b"x", 8)
                .unwrap();
        let payroll =
            SegmentDescriptor::describe("payroll.records", Kind::Records, "payroll", b"y", 8)
                .unwrap();
        let manifest = build(sample(), &[("ledger".into(), 2)], vec![ledger, payroll]);
        assert_eq!(manifest.segments.len(), 1);
    }
}
