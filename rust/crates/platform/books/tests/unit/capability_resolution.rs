//! A Hustle and a Sole Trader shown with the same translated name resolve by their own ids, each to its own answer.

use vimbai_books::capabilities::definition::{CapabilityId, Definition};
use vimbai_books::capabilities::resolution::{resolve, Mode, Question};
use vimbai_books::contracts::Outcome;
use vimbai_books::foundation::book_type::BookTypeId;

use crate::support::*;

#[test]
fn profiles_resolve_by_id_not_by_label() {
    let payroll = Definition {
        id: CapabilityId::new("payroll", 1),
        owner_supports: true,
        offered_to: vec![BookTypeId::SoleTrader],
        depends_on: vec![],
        paid: false,
    };
    let yes = Outcome::Qualified(true);
    let ask = |profile_id| {
        resolve(&Question {
            definition: &payroll,
            classification: &profile(profile_id),
            role_granted: &yes,
            entitled: &yes,
            mode: Mode::Online,
            modes_supported: &[Mode::Online],
        })
    };
    assert!(ask(BookTypeId::SoleTrader).is_available());
    assert_eq!(ask(BookTypeId::Hustle).code(), "unsupported");
}
