//! Fixtures shared by the Books acceptance tests: synthetic Books and containers built only through the crate's public
//! interface, with no live data.
#![allow(dead_code)]

use serde_json::{json, Value};
use vimbai_books::container::manifest::book_manifest::BookManifest;
use vimbai_books::container::manifest::component_manifest::ComponentEntry;
use vimbai_books::container::manifest::Manifest;
use vimbai_books::container::segments::descriptor::{Kind, SegmentDescriptor};
use vimbai_books::container::serialization::records;
use vimbai_books::container::writer::creation::create_with;
use vimbai_books::container::writer::staging::Staged;
use vimbai_books::foundation::book_type::{BookTypeId, Classification};
use vimbai_books::foundation::identity::BookId;

pub fn book(id: &str) -> BookId {
    BookId::parse(id).unwrap()
}

pub fn profile(profile: BookTypeId) -> Classification {
    Classification::Resolved {
        profile,
        edition: 1,
    }
}

pub fn legacy(tier: &str) -> Classification {
    Classification::Unresolved {
        legacy_tier: Some(tier.to_owned()),
    }
}

/// Synthetic journal rows: `count` entries numbered from 1, each with an owner and an amount as text.
pub fn journal(book_id: &str, owner: &str, count: i64) -> Vec<Value> {
    (1..=count)
        .map(|seq| json!({"id": format!("{book_id}-e{seq}"), "book_id": book_id, "owner": owner, "sequence": seq, "amount": format!("{seq}.00")}))
        .collect()
}

/// A container for one Book with the given components' rows, chunked small so every test crosses chunk boundaries.
pub fn container(
    book_id: &str,
    classification: Classification,
    components: &[(&str, Vec<Value>)],
    through: i64,
) -> (Manifest, Vec<u8>) {
    let mut staged = Staged::default();
    let mut segments = Vec::new();
    let mut entries = Vec::new();
    for (component, rows) in components {
        let bytes = records::write(rows).unwrap();
        let descriptor = SegmentDescriptor::describe(
            &format!("{component}.records"),
            Kind::Records,
            component,
            &bytes,
            64,
        )
        .unwrap();
        staged.add(descriptor.clone(), bytes).unwrap();
        segments.push(descriptor);
        entries.push(ComponentEntry {
            id: (*component).to_owned(),
            schema_version: 1,
        });
    }
    let manifest = Manifest::new(
        BookManifest {
            book: book(book_id),
            classification,
            owner_ref: format!("tenancy:{book_id}:owner"),
            through_sequence: through,
            taken_at: "2027-01-02T00:00:00Z".into(),
        },
        entries,
        vec![],
        segments,
    );
    let bytes = create_with(&manifest, &staged, 64).unwrap();
    (manifest, bytes)
}
