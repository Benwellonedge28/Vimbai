#![forbid(unsafe_code)]
//! Resolving a capability for a Hustle, a Sole Trader and an older Business: three different answers, checked before
//! timing.

mod support;

use vimbai_books::capabilities::definition::{CapabilityId, Definition};
use vimbai_books::capabilities::resolution::{resolve, Mode, Question};
use vimbai_books::contracts::Outcome;
use vimbai_books::foundation::book_type::BookTypeId;

fn main() {
    let invoices = Definition {
        id: CapabilityId::new("invoices", 1),
        owner_supports: true,
        offered_to: vec![BookTypeId::SoleTrader],
        depends_on: vec![],
        paid: true,
    };
    let yes = Outcome::Qualified(true);
    let cases = [
        (
            support::fixtures::profile(BookTypeId::Hustle),
            "unsupported",
        ),
        (
            support::fixtures::profile(BookTypeId::SoleTrader),
            "available",
        ),
        (support::fixtures::legacy("business"), "unresolved"),
    ];
    for (classification, expected) in &cases {
        let ask = || {
            resolve(&Question {
                definition: &invoices,
                classification,
                role_granted: &yes,
                entitled: &yes,
                mode: Mode::Online,
                modes_supported: &[Mode::Online],
            })
        };
        assert_eq!(ask().code(), *expected);
        support::time(&format!("resolve for {expected}"), 10_000, ask);
    }
}
