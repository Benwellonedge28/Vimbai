//! Resource limits for one protected journal operation.

use std::num::NonZeroUsize;

use serde::Deserialize;
use vimbai_store::StoreError;

use super::{computational_budget, exhaustion, memory_budget};

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalAmountLimits {
    pub max_lines: NonZeroUsize,
    pub max_operand_bytes: NonZeroUsize,
    pub max_scan_work: NonZeroUsize,
}

pub(crate) struct JournalAmountMeter {
    operand_bytes: usize,
    work: usize,
}

impl JournalAmountMeter {
    pub(crate) fn start(limits: JournalAmountLimits, lines: usize) -> Result<Self, StoreError> {
        if lines > limits.max_lines.get() {
            return Err(exhaustion::line_budget());
        }
        let mut work = limits.max_scan_work.get();
        computational_budget::charge(&mut work, lines)?;
        Ok(Self {
            operand_bytes: limits.max_operand_bytes.get(),
            work,
        })
    }

    pub(crate) fn operand(&mut self, bytes: usize) -> Result<(), StoreError> {
        memory_budget::charge(&mut self.operand_bytes, bytes)?;
        computational_budget::charge(&mut self.work, bytes)
    }
}
