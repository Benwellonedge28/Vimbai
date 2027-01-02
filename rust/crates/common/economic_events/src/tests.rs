//! D141-A, B, C and E, with made-up Books.

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_contracts::identity::ContractId;
use vimbai_units::quantities::Quantity;
use vimbai_units::registry::bundled;

use crate::corrections::{admit, Admission};
use crate::effects::EconomicEffect;
use crate::foundation::EconomicEvent;
use crate::historical::as_known;
use crate::identity::{EventId, EventNamespace};
use crate::measurements::MonetaryAmount;
use crate::participants::{Participant, ParticipantRole};
use crate::registry::EventTypeRegistry;
use crate::relationships::fulfilment;
use crate::resources::ResourceLeg;
use crate::temporal::{KnowledgeTime, OccurrenceTime};
use crate::EventError;

fn day(text: &str) -> CivilDate {
    read_date(text).expect("a day")
}

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 1_000_000,
        bytes: 10_000_000,
    })
}

fn units(figure: &str) -> Quantity {
    let budget = &mut budget();
    let each = bundled().read("each", budget).expect("a unit");
    Quantity::parse(figure, each, budget).expect("a quantity")
}

fn id(book: &str, source: &str) -> EventId {
    EventId::new(
        EventNamespace::new(book, "till-1").expect("a namespace"),
        source,
    )
    .expect("an id")
}

fn event(
    book: &str,
    source: &str,
    kind: &str,
    money: Option<&str>,
    goods: Option<&str>,
    recorded: &str,
) -> EconomicEvent {
    EconomicEvent {
        id: id(book, source),
        kind: kind.to_owned(),
        occurred: OccurrenceTime::OnDay(day("2027-01-10")),
        known: KnowledgeTime::new(None, day(recorded)).expect("times"),
        participants: vec![
            Participant::new(ParticipantRole::ReportingEntity, book).expect("a participant"),
            Participant::new(ParticipantRole::Counterparty, "customer-7").expect("a participant"),
        ],
        effect: EconomicEffect {
            money: money.map(|written| MonetaryAmount::read(written, "USD")),
            resources: goods
                .map(|figure| vec![ResourceLeg::new("widget", units(figure)).expect("a leg")])
                .unwrap_or_default(),
        },
        contract: None,
        corrects: None,
        description: "widgets".to_owned(),
    }
}

#[test]
fn one_source_number_in_two_books_is_two_events_and_a_day_is_not_an_instant() {
    let kinds = EventTypeRegistry::bundled();
    let mine = event("book-1", "8", "sale", Some("12"), None, "2027-01-10")
        .check(&kinds)
        .expect("an event");
    let theirs = event("book-2", "8", "sale", Some("12"), None, "2027-01-10")
        .check(&kinds)
        .expect("an event");
    assert_ne!(mine.id, theirs.id);
    assert_eq!(admit(std::slice::from_ref(&mine), &theirs), Admission::New);
    assert_eq!(mine.occurred.instant(), None);
    let at = OccurrenceTime::At {
        instant: "2027-01-10T23:30:00Z".to_owned(),
        local_day: day("2027-01-11"),
    };
    assert_eq!(
        (at.day(), at.instant()),
        (day("2027-01-11"), Some("2027-01-10T23:30:00Z"))
    );
}

#[test]
fn money_and_goods_stay_separate_legs_and_a_missing_amount_is_not_zero() {
    let kinds = EventTypeRegistry::bundled();
    let both = event("book-1", "1", "sale", Some("12"), Some("2"), "2027-01-10")
        .check(&kinds)
        .expect("an event");
    assert!(matches!(
        both.effect.single_value(),
        Err(EventError::NotDetermined(_))
    ));
    assert_eq!(
        both.effect
            .money_known()
            .expect("known")
            .map(|(amount, _)| amount.to_fixed(2)),
        Some("12.00".to_owned())
    );
    assert_eq!(MonetaryAmount::read("", "USD"), MonetaryAmount::Missing);
    assert!(matches!(
        MonetaryAmount::read("twelve", "USD"),
        MonetaryAmount::Invalid(_)
    ));
    assert!(MonetaryAmount::read("0", "USD")
        .known()
        .is_some_and(|(amount, _)| amount.is_zero()));
    let missing = event("book-1", "2", "sale", Some(""), None, "2027-01-10")
        .check(&kinds)
        .expect("an event");
    assert!(missing.effect.money_known().is_err());
    assert!(event(
        "book-1",
        "3",
        "delivery",
        Some("12"),
        Some("2"),
        "2027-01-10"
    )
    .check(&kinds)
    .is_err());
    assert!(event("book-1", "4", "sale", None, None, "2027-01-10")
        .check(&kinds)
        .is_err());
}

#[test]
fn a_correction_recorded_later_changes_the_later_reading_and_never_the_earlier_one_and_a_replay_counts_once(
) {
    let kinds = EventTypeRegistry::bundled();
    let order = event("book-1", "o-1", "order", None, Some("10"), "2027-01-10")
        .check(&kinds)
        .expect("an order");
    let delivered = event("book-1", "d-1", "delivery", None, Some("6"), "2027-01-12")
        .check(&kinds)
        .expect("a delivery");
    let mut corrected = event(
        "book-1",
        "d-1-fix",
        "delivery",
        None,
        Some("5"),
        "2027-01-20",
    );
    corrected.corrects = Some(delivered.id.clone());
    let corrected = corrected.check(&kinds).expect("a correction");
    let held = vec![order.clone(), delivered.clone(), corrected];
    assert_eq!(admit(&held, &delivered), Admission::Repeat);
    let mut rival = delivered.clone();
    rival.description = "other widgets".to_owned();
    assert_eq!(admit(&held, &rival), Admission::Conflict);
    let budget = &mut budget();
    let read = |cutoff: &str, budget: &mut WorkBudget| {
        let known = as_known(&held, day(cutoff));
        let doing: Vec<&EconomicEvent> = known
            .iter()
            .copied()
            .filter(|one| one.kind == "delivery")
            .collect();
        let found = fulfilment(&order, &doing, "widget", budget).expect("a fulfilment");
        (
            found.done.value().numerator().to_string(),
            found.remaining.value().numerator().to_string(),
        )
    };
    assert_eq!(read("2027-01-15", budget), ("6".to_owned(), "4".to_owned()));
    assert_eq!(read("2027-01-25", budget), ("5".to_owned(), "5".to_owned()));
}

#[test]
fn an_event_that_matches_another_books_byte_for_byte_cannot_correct_it_or_name_its_contract() {
    let kinds = EventTypeRegistry::bundled();
    let theirs = event("book-2", "d-1", "delivery", None, Some("6"), "2027-01-12");
    let mut mine = event(
        "book-1",
        "d-1-fix",
        "delivery",
        None,
        Some("6"),
        "2027-01-20",
    );
    mine.corrects = Some(theirs.id.clone());
    assert!(matches!(
        mine.clone().check(&kinds),
        Err(EventError::ScopeMismatch(_))
    ));
    mine.corrects = None;
    mine.contract = Some(ContractId::new("book-2", "S-1").expect("a contract"));
    assert!(matches!(
        mine.check(&kinds),
        Err(EventError::ScopeMismatch(_))
    ));
}
