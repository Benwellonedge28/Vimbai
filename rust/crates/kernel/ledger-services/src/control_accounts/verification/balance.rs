//! The variance worked again from the evidence, and only when both sides were read whole.

use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::control_totals::{check_control, ControlCheck};

pub fn recheck(control: &Money, members: &[Money], members_complete: bool) -> ControlCheck {
    check_control(control, members, members_complete)
}
