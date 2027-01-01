//! Time across the public face: an entry for day 2 recorded on day 4 is absent from what was known on day 3 and present in what was known
//! on day 5, and its effective day never changes.

#![forbid(unsafe_code)]

use vimbai_common::temporal::CivilDate;
use vimbai_ledger_core::temporal::bitemporal::effective_history::{view, Fact};

#[test]
fn a_backdated_entry_appears_only_from_when_it_was_recorded() {
    let day = |d| CivilDate::new(2027, 1, d).expect("a day");
    let facts = [Fact {
        effective: day(2),
        recorded: 4,
        value: "late bill",
    }];
    assert!(view(&facts, day(10), 3).is_empty());
    assert_eq!(view(&facts, day(10), 5).len(), 1);
    assert_eq!(facts[0].effective, day(2));
}

mod support;

#[test]
fn an_original_and_its_later_correction_stay_two_entries_in_their_own_periods() {
    let (original, correction) = support::histories::original_and_correction("b");
    assert_ne!(original.id, correction.id);
    assert_ne!(original.effective, correction.effective);
    assert_eq!(original.lines[0].debit.to_fixed(6), "10.000000");
    assert_eq!(correction.lines[0].debit.to_fixed(6), "2.000000");
}
