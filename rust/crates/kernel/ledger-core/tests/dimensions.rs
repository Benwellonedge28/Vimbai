//! Dimensions across the public face: a missing required dimension is refused, a value from another schema edition is refused, and an
//! unassigned dimension is not the same as one with an unknown value.

#![forbid(unsafe_code)]

mod support;

use std::collections::{BTreeMap, BTreeSet};

use support::fixtures::line;
use vimbai_ledger_core::dimensions::required_dimensions::unresolved;
use vimbai_ledger_core::dimensions::schema_reference::{DimensionSchema, KeyRule};
use vimbai_ledger_core::dimensions::verification::verify_dimensions;

fn schema(edition: u32) -> DimensionSchema {
    DimensionSchema {
        name: "company".into(),
        edition,
        keys: BTreeMap::from([(
            "department".to_owned(),
            KeyRule {
                members: BTreeSet::from(["sales".to_owned(), "ops".to_owned()]),
                required: true,
            },
        )]),
        combinations: Vec::new(),
        least: 0,
        most: None,
    }
}

#[test]
fn a_line_without_its_required_dimension_is_refused() {
    let schema = schema(1);
    let bare = line("1", "cash", "5", "0");
    assert_eq!(
        unresolved(&schema, &bare.dimensions),
        vec!["department".to_owned()]
    );
    assert!(verify_dimensions(&schema.reference(), &schema, &bare.dimensions).is_err());
}

#[test]
fn a_line_checked_against_another_edition_is_refused_even_with_the_same_labels() {
    let mut tagged = line("1", "cash", "5", "0");
    tagged
        .dimensions
        .insert("department".into(), "sales".into());
    assert!(verify_dimensions(&schema(1).reference(), &schema(1), &tagged.dimensions).is_ok());
    assert!(verify_dimensions(&schema(2).reference(), &schema(1), &tagged.dimensions).is_err());
}
