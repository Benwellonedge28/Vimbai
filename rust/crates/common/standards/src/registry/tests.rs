use vimbai_jurisdiction::identity::JurisdictionId;

use crate::adoption::{AdoptionMethod, AdoptionRecord};
use crate::authorities::IssuingBody;
use crate::definitions::Standard;
use crate::editions::StandardEdition;
use crate::identity::{AuthorityId, EditionId, StandardId};
use crate::licensing::{citation, DistributionRights};
use crate::registry::{find_by_title, StandardsRegistry};
use crate::tests::day;
use crate::StandardsError;

fn body(id: &str) -> IssuingBody {
    IssuingBody::new(AuthorityId::read(id).expect("an id"), id).expect("a body")
}

fn standard(id: &str, title: &str, issuer: &str) -> Standard {
    Standard::new(
        StandardId::read(id).expect("an id"),
        title,
        Some(AuthorityId::read(issuer).expect("an id")),
        DistributionRights::CitationOnly,
    )
    .expect("a standard")
}

fn edition(id: &str, published: &str, applies: &str) -> StandardEdition {
    StandardEdition::new(
        EditionId::read(id).expect("an id"),
        Some(day(published)),
        day(applies),
        "a synthetic table",
    )
    .expect("an edition")
}

#[test]
fn two_publishers_with_one_title_are_not_answered_by_the_first() {
    let held = StandardsRegistry::build(
        "test",
        vec![body("test/one"), body("test/two")],
        vec![
            standard("test/a", "Reporting for small entities", "test/one"),
            standard("test/b", "Reporting for small entities", "test/two"),
        ],
        Vec::new(),
        Vec::new(),
    )
    .expect("a register");
    let asked = find_by_title(&held, "Reporting for small entities", None);
    assert!(
        matches!(asked, Err(StandardsError::Ambiguous { ref candidates, .. }) if candidates.len() == 2),
        "{asked:?}"
    );
    let named = find_by_title(
        &held,
        "reporting for small entities",
        Some(&AuthorityId::read("test/two").expect("an id")),
    );
    assert_eq!(named.expect("one").id.to_string(), "test/b");
}

#[test]
fn an_edition_published_in_june_adopted_in_july_and_applying_in_august_is_not_used_in_july() {
    let place = JurisdictionId::read("vimbai/zw").expect("a place");
    let held = StandardsRegistry::build(
        "test",
        vec![body("test/board"), body("test/national")],
        vec![standard("test/s", "A standard", "test/board")],
        vec![
            edition("test/s@1", "2020-01-01", "2020-01-01"),
            edition("test/s@2", "2026-06-10", "2026-08-01"),
        ],
        vec![AdoptionRecord {
            edition: EditionId::read("test/s@2").expect("an id"),
            place: place.clone(),
            adopted_by: AuthorityId::read("test/national").expect("an id"),
            adopted_on: day("2026-07-15"),
            applies_from: day("2026-08-01"),
            method: AdoptionMethod::Full,
            source: "a synthetic notice".to_owned(),
        }
        .check()
        .expect("an adoption")],
    )
    .expect("a register");
    let id = StandardId::read("test/s").expect("an id");
    let july = held
        .applicable(&id, day("2026-07-01"), day("2026-07-31"))
        .expect("an edition");
    assert_eq!(july.edition.id.label(), "1");
    assert_eq!(july.published_not_yet_applicable.len(), 1);
    assert!(held.adopted_in(&place, day("2026-07-31")).is_empty());
    let august = held
        .applicable(&id, day("2026-08-01"), day("2026-08-01"))
        .expect("an edition");
    assert_eq!(august.edition.id.label(), "2");
    assert_eq!(held.adopted_in(&place, day("2026-08-01")).len(), 1);
    let before_june = held
        .applicable(&id, day("2026-08-01"), day("2026-05-31"))
        .expect("an edition");
    assert_eq!(
        before_june.edition.id.label(),
        "1",
        "an edition not yet published is not known"
    );
}

#[test]
fn a_restricted_standard_gives_a_citation_and_never_its_text() {
    let held = StandardsRegistry::bundled();
    let smes = held
        .standard(&StandardId::read("ifrs/ifrs-for-smes").expect("an id"))
        .expect("held");
    let third = held
        .find_edition(&EditionId::read("ifrs/ifrs-for-smes@2025").expect("an id"))
        .expect("held");
    let cited = citation(
        smes,
        Some("International Accounting Standards Board"),
        third,
    );
    assert!(!cited.text_permitted);
    assert_eq!(
        (cited.edition.as_str(), cited.applies_from.as_str()),
        ("2025", "2027-01-01")
    );
}

#[test]
fn the_bundled_register_names_the_edition_that_applies_to_a_year() {
    let held = StandardsRegistry::bundled();
    let id = StandardId::read("ifrs/ifrs-for-smes").expect("an id");
    assert_eq!(
        held.applicable(&id, day("2026-01-01"), day("2026-12-29"))
            .expect("an edition")
            .edition
            .id
            .label(),
        "2015"
    );
    assert_eq!(
        held.applicable(&id, day("2027-01-01"), day("2026-12-29"))
            .expect("an edition")
            .edition
            .id
            .label(),
        "2025"
    );
    assert!(held
        .applicable(&id, day("2008-01-01"), day("2026-12-29"))
        .is_err());
}

#[test]
fn a_book_may_add_its_own_basis_and_nothing_else() {
    let held = StandardsRegistry::bundled();
    let own = Standard::new(
        StandardId::read("book/cash-basis").expect("an id"),
        "Our cash basis",
        None,
        DistributionRights::TextPermitted,
    )
    .expect("a standard");
    let with = held
        .with_own(
            own,
            vec![StandardEdition::new(
                EditionId::read("book/cash-basis@1").expect("an id"),
                None,
                day("2026-01-01"),
                "the owner",
            )
            .expect("an edition")],
        )
        .expect("added");
    assert_eq!(with.standards().count(), 2);
    let public = standard("ifrs/other", "Other", "ifrs/iasb");
    assert!(held.with_own(public, Vec::new()).is_err());
    let twice = held.with_own(
        Standard::new(
            StandardId::read("book/x").expect("an id"),
            "X",
            None,
            DistributionRights::TextPermitted,
        )
        .expect("a standard"),
        vec![
            StandardEdition::new(
                EditionId::read("book/x@1").expect("an id"),
                None,
                day("2026-01-01"),
                "the owner",
            )
            .expect("an edition"),
            StandardEdition::new(
                EditionId::read("book/x@2").expect("an id"),
                None,
                day("2026-01-01"),
                "the owner",
            )
            .expect("an edition"),
        ],
    );
    assert!(matches!(twice, Err(StandardsError::Conflict(_))));
}
