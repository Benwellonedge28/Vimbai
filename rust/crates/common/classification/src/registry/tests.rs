//! The acceptance cases of the design, on small schemes made for them.

use vimbai_common::validation::{WorkBudget, WorkCost};

use super::*;
use crate::assignments::{AssignmentMethod, ClassificationAssignment, Period, SubjectReference};
use crate::classification::{classify, ClassificationResult};
use crate::codes::ClassificationCode;
use crate::concepts::ClassificationConcept;
use crate::identity::{ConceptId, SchemeId, SchemeRevisionId};
use crate::relationships::ConceptRelationship;
use crate::schemes::{ClassificationScheme, Structure};
use crate::traversal::{ancestors, descendants};
use crate::ClassificationError;

pub(crate) fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost::work(1_000_000))
}

pub(crate) fn id(text: &str) -> ConceptId {
    ConceptId::new(text).expect("an identity")
}

pub(crate) fn revision(scheme: &str, edition: &str) -> SchemeRevisionId {
    SchemeRevisionId::new(SchemeId::read(scheme).expect("a scheme"), edition).expect("an edition")
}

pub(crate) fn concept(key: &str, code: &str, label: &str) -> ClassificationConcept {
    ClassificationConcept::new(id(key), ClassificationCode::new(code).expect("a code"))
        .labelled("en", label)
        .expect("a label")
}

pub(crate) fn edition(
    scheme: &str,
    number: &str,
    structure: Structure,
    concepts: Vec<ClassificationConcept>,
    broader: &[(&str, &str)],
) -> Result<SchemeEdition, ClassificationError> {
    let mut builder = EditionBuilder::new(
        ClassificationScheme::new(
            revision(scheme, number),
            "a test scheme",
            structure,
            "made for a test",
        )
        .expect("a scheme")
        .verified(),
    );
    for one in concepts {
        builder = builder.concept(one);
    }
    for (narrower, wider) in broader {
        builder = builder.relationship(
            ConceptRelationship::broader(&id(narrower), &id(wider)).expect("a relationship"),
        );
    }
    builder.build(&mut budget())
}

/// L01: two schemes use the code 100.
#[test]
fn a_code_in_two_schemes_is_not_answered_by_one_of_them_silently() {
    let first = edition(
        "test/a",
        "1",
        Structure::Flat,
        vec![concept("farming", "100", "Farming")],
        &[],
    )
    .expect("an edition");
    let second = edition(
        "test/b",
        "1",
        Structure::Flat,
        vec![concept("mining", "100", "Mining")],
        &[],
    )
    .expect("an edition");
    let register = ClassificationRegistry::new()
        .with(first)
        .and_then(|one| one.with(second))
        .expect("a register");
    let lookup = |scheme: Option<&str>, edition: Option<&str>, code: &str| {
        register.lookup(&CodeQuery {
            code: code.to_owned(),
            scheme: scheme.map(|one| SchemeId::read(one).expect("a scheme")),
            edition: edition.map(str::to_owned),
        })
    };
    match lookup(None, None, "100").expect("an answer") {
        CodeLookup::MultipleCandidates(all) => assert_eq!(all.len(), 2),
        other => panic!("{other:?}"),
    }
    match lookup(Some("test/b"), None, "100").expect("an answer") {
        CodeLookup::Resolved(one) => assert_eq!(one.concept, id("mining")),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        lookup(Some("test/a"), Some("1"), "0100").expect("an answer"),
        CodeLookup::Unknown
    );
    assert!(matches!(
        lookup(Some("test/a"), Some("9"), "100"),
        Err(ClassificationError::EditionUnavailable(_))
    ));
}

/// L03: a label changed in a later edition does not change the earlier one.
#[test]
fn a_renamed_category_keeps_its_old_label_in_the_old_edition() {
    let old = edition(
        "book.b1/groups",
        "1",
        Structure::Tree,
        vec![concept("cash", "1100", "Cash")],
        &[],
    )
    .expect("an edition");
    let new = edition(
        "book.b1/groups",
        "2",
        Structure::Tree,
        vec![concept("cash", "1100", "Cash and bank")],
        &[],
    )
    .expect("an edition");
    let register = ClassificationRegistry::new()
        .with(old)
        .and_then(|one| one.with(new))
        .expect("a register");
    let label = |number: &str| {
        register
            .edition(&revision("book.b1/groups", number))
            .and_then(|one| one.concept(&id("cash")))
            .map(|one| one.label("en").map(str::to_owned))
            .expect("a category")
    };
    assert_eq!(label("1").as_deref(), Some("Cash"));
    assert_eq!(label("2").as_deref(), Some("Cash and bank"));
    let different = edition(
        "book.b1/groups",
        "1",
        Structure::Tree,
        vec![concept("cash", "1100", "Money")],
        &[],
    )
    .expect("an edition");
    assert!(
        matches!(
            register.with(different),
            Err(ClassificationError::Conflict(_))
        ),
        "an edition is never changed"
    );
}

/// L04: a category of a scheme whose source has not been checked is refused, with its reference kept.
#[test]
fn a_category_of_an_unchecked_scheme_is_not_relied_on() {
    let unchecked = EditionBuilder::new(
        ClassificationScheme::new(
            revision("test/industries", "draft"),
            "industries",
            Structure::Flat,
            "a copy found somewhere",
        )
        .expect("a scheme"),
    )
    .concept(concept("farming", "01", "Farming"))
    .build(&mut budget())
    .expect("an edition");
    let reference = unchecked.reference(&id("farming")).expect("a reference");
    let register = ClassificationRegistry::new()
        .with(unchecked)
        .expect("a register");
    assert!(matches!(
        register.qualify(&reference),
        Err(ClassificationError::Unverified(_))
    ));
    assert_eq!(reference.to_string(), "test/industries@draft#farming");
}

#[test]
fn a_tree_has_one_broader_category_a_flat_scheme_none_and_nothing_is_broader_than_itself() {
    let three = || {
        vec![
            concept("a", "1", "A"),
            concept("b", "2", "B"),
            concept("c", "3", "C"),
        ]
    };
    assert!(edition(
        "test/t",
        "1",
        Structure::Tree,
        three(),
        &[("c", "a"), ("c", "b")]
    )
    .is_err());
    assert!(edition(
        "test/t",
        "1",
        Structure::Graph,
        three(),
        &[("c", "a"), ("c", "b")]
    )
    .is_ok());
    assert!(edition("test/t", "1", Structure::Flat, three(), &[("c", "a")]).is_err());
    let looped = edition(
        "test/t",
        "1",
        Structure::Graph,
        three(),
        &[("a", "b"), ("b", "c"), ("c", "a")],
    );
    assert!(matches!(looped, Err(ClassificationError::Cycle(_))));
    let same_code = vec![concept("a", "1", "A"), concept("b", "1", "B")];
    assert!(matches!(
        edition("test/t", "1", Structure::Flat, same_code, &[]),
        Err(ClassificationError::Conflict(_))
    ));
    assert!(matches!(
        edition("test/t", "1", Structure::Tree, three(), &[("a", "z")]),
        Err(ClassificationError::Unknown(_))
    ));
}

#[test]
fn ancestors_and_descendants_are_found_once_each_nearest_first() {
    let all = vec![
        concept("assets", "1", "Assets"),
        concept("current", "11", "Current"),
        concept("cash", "111", "Cash"),
        concept("liquid", "9", "Liquid"),
    ];
    let groups = edition(
        "test/g",
        "1",
        Structure::Graph,
        all,
        &[
            ("current", "assets"),
            ("cash", "current"),
            ("cash", "liquid"),
            ("liquid", "assets"),
        ],
    )
    .expect("an edition");
    let up: Vec<String> = ancestors(&groups, &id("cash"), &mut budget())
        .expect("found")
        .iter()
        .map(|one| one.to_string())
        .collect();
    assert_eq!(up, ["current", "liquid", "assets"]);
    let down: Vec<String> = descendants(&groups, &id("assets"), &mut budget())
        .expect("found")
        .iter()
        .map(|one| one.to_string())
        .collect();
    assert_eq!(down, ["current", "liquid", "cash"]);
    let mut tiny = WorkBudget::new(WorkCost::work(1));
    assert!(matches!(
        ancestors(&groups, &id("cash"), &mut tiny),
        Err(ClassificationError::Resource(_))
    ));
}

#[test]
fn a_suggestion_is_never_taken_as_settled_and_unclassified_is_said() {
    let groups = edition(
        "test/g",
        "1",
        Structure::Flat,
        vec![concept("cash", "1", "Cash"), concept("bank", "2", "Bank")],
        &[],
    )
    .expect("an edition");
    let subject = SubjectReference::new("account/1000").expect("a subject");
    let placed = |key: &str, method| ClassificationAssignment {
        subject: subject.clone(),
        reference: groups.reference(&id(key)).expect("a reference"),
        method,
        period: Period::ALWAYS,
    };
    let scheme = SchemeId::read("test/g").expect("a scheme");
    let today = crate::tests::day("2026-12-28");
    assert_eq!(
        classify(&[], &subject, &scheme, today),
        ClassificationResult::Unclassified
    );
    let suggested = [placed("cash", AssignmentMethod::Suggested)];
    assert_eq!(
        classify(&suggested, &subject, &scheme, today).outcome(),
        "suggested"
    );
    let both = [
        placed("cash", AssignmentMethod::Manual),
        placed("bank", AssignmentMethod::Manual),
    ];
    assert_eq!(
        classify(&both, &subject, &scheme, today).outcome(),
        "multiple"
    );
    let one = [
        placed("bank", AssignmentMethod::Manual),
        placed("cash", AssignmentMethod::Suggested),
    ];
    assert_eq!(
        classify(&one, &subject, &scheme, today).outcome(),
        "resolved"
    );
}
