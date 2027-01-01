//! A summary of breaks: open ones counted by kind, and the money they leave unexplained by currency. Only open breaks count as money
//! at risk.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::control_accounts::errors::record::BreakRecord;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Summary {
    pub open_by_kind: BTreeMap<String, usize>,
    pub at_risk: Money,
    pub closed: usize,
}

pub fn of(breaks: &[BreakRecord]) -> Summary {
    let mut summary = Summary {
        at_risk: Money::zero(),
        ..Summary::default()
    };
    for record in breaks {
        if record.status.open() {
            *summary
                .open_by_kind
                .entry(record.kind.recorded_as.clone())
                .or_default() += 1;
            summary.at_risk = summary
                .at_risk
                .plus(&record.observed.minus(&record.expected).abs());
        } else {
            summary.closed += 1;
        }
    }
    summary
}
