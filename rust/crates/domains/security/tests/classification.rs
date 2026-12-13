#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use vimbai_service_security::classification::{
    assignments::Assignment,
    clearance::Clearance,
    compartments::Compartment,
    dominance::dominates,
    migration::migrate_label,
    model::{Classification, Definition},
    registry::ClassificationRegistry,
};

#[test]
fn dominance_requires_rank_compartment_and_current_registry() {
    let payroll = Compartment::new("payroll").unwrap();
    let registry = ClassificationRegistry::new(
        "rules-2",
        [
            Definition {
                label: "office".into(),
                rank: 1,
            },
            Definition {
                label: "protected".into(),
                rank: 2,
            },
        ],
        [payroll.clone()],
    )
    .unwrap();
    let required = Classification {
        registry_version: "rules-2".into(),
        label: "office".into(),
        compartments: BTreeSet::from([payroll.clone()]),
    };
    let high_rank = Classification {
        label: "protected".into(),
        compartments: BTreeSet::new(),
        ..required.clone()
    };
    let without_compartment = Clearance::new(&registry, high_rank.clone()).unwrap();
    assert!(!dominates(&registry, &without_compartment, &required).unwrap());

    let with_compartment = Clearance::new(
        &registry,
        Classification {
            compartments: BTreeSet::from([payroll]),
            ..high_rank
        },
    )
    .unwrap();
    let assignment = Assignment::new("book-a".into(), "subject".into(), with_compartment).unwrap();
    assert!(assignment.for_subject("book-b", "subject").is_err());
    let granted = assignment.for_subject("book-a", "subject").unwrap();
    assert!(dominates(&registry, granted, &required).unwrap());
    assert!(dominates(
        &registry,
        granted,
        &Classification {
            registry_version: "rules-1".into(),
            ..required.clone()
        }
    )
    .is_err());
    assert!(dominates(
        &registry,
        granted,
        &Classification {
            label: "unknown".into(),
            ..required
        }
    )
    .is_err());
}

#[test]
fn legacy_migration_requires_an_explicit_mapping() {
    let registry = ClassificationRegistry::new(
        "rules-1",
        [Definition {
            label: "office".into(),
            rank: 1,
        }],
        [],
    )
    .unwrap();
    assert!(migrate_label("standard", &BTreeMap::new(), &registry).is_err());
    let mapping = BTreeMap::from([("standard".to_owned(), "office".to_owned())]);
    assert_eq!(
        migrate_label("standard", &mapping, &registry)
            .unwrap()
            .label,
        "office"
    );
}
