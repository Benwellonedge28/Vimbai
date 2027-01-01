//! Adjustments across the public face: a correction dated in an earlier period leaves the original as it was and does not appear in what
//! was known before it was recorded.

#![forbid(unsafe_code)]

mod support;

use support::histories::original_and_correction;
use vimbai_ledger_core::corrections::adjustment::linkage::link;
use vimbai_ledger_core::corrections::adjustment::verification::{
    verify_adjustment, AdjustmentStanding,
};
use vimbai_ledger_core::journal::immutable_payload::view_with_corrections;
use vimbai_ledger_core::temporal::bitemporal::effective_history::{view, Fact};

#[test]
fn a_correction_leaves_the_original_and_the_earlier_view_as_they_were() {
    let (original, correction) = original_and_correction("b");
    let linked = link(Some(original.id.clone()), Some(1)).expect("linked");
    assert_eq!(
        verify_adjustment(&correction, &linked, &original, None),
        Ok(AdjustmentStanding::BalancedNotCommitted)
    );
    let shown = view_with_corrections(&original, &[&correction]);
    assert_eq!(shown.debits.to_fixed(6), "10.000000");
    let day = original.effective.expect("a day");
    let facts = [
        Fact {
            effective: day,
            recorded: 1,
            value: "original",
        },
        Fact {
            effective: day,
            recorded: 9,
            value: "correction",
        },
    ];
    assert_eq!(view(&facts, day, 5).len(), 1);
    assert_eq!(view(&facts, day, 10).len(), 2);
}
