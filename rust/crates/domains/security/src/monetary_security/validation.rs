//! Enforce the protected manual journal contract before accounting allocates Money values.

use std::num::NonZeroUsize;

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use super::{
    currency_binding::reject_unsupported_selectors,
    precision::input_validation::inspect_journal_amounts,
    resources::{JournalAmountLimits, JournalAmountMeter},
};

pub fn check_manual_journal(
    payload: &Value,
    digits: NonZeroUsize,
    limits: Option<JournalAmountLimits>,
) -> Result<(), StoreError> {
    reject_unsupported_selectors(payload)?;
    let lines = payload["lines"]
        .as_array()
        .ok_or_else(|| refused("protected journals require a line list"))?;
    let mut meter = limits
        .map(|limits| JournalAmountMeter::start(limits, lines.len()))
        .transpose()?;
    inspect_journal_amounts(lines, digits, reject_unsupported_selectors, |operand| {
        if let Some(meter) = &mut meter {
            meter.operand(operand.len())?;
        }
        Ok(())
    })
}
