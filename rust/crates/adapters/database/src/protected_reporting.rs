//! A bounded, command-bound snapshot for the accounting report calculators.

use std::num::NonZeroUsize;

use serde_json::{json, Value};

use crate::{
    read::refused, StoreError, BANK_RECONCILIATION, CASH_BANK_ACCOUNT, JOURNAL_ENTRY, JOURNAL_LINE,
    LEDGER_ACCOUNT,
};

#[derive(Clone, Copy)]
pub struct ReportBudget {
    records: NonZeroUsize,
    bytes: NonZeroUsize,
}

impl ReportBudget {
    pub fn new(records: NonZeroUsize, bytes: NonZeroUsize) -> Self {
        Self { records, bytes }
    }

    pub fn byte_limit(self) -> NonZeroUsize {
        self.bytes
    }

    pub(crate) fn probes(self) -> Result<(i64, i64), StoreError> {
        let invalid = || refused("report snapshot budget exceeds provider capacity");
        let records = self.records.get().checked_add(1).ok_or_else(invalid)?;
        Ok((
            i64::try_from(records).map_err(|_| invalid())?,
            i64::try_from(self.bytes.get()).map_err(|_| invalid())?,
        ))
    }

    pub(crate) fn require_complete(
        self,
        rows: &[(String, Option<String>)],
    ) -> Result<(), StoreError> {
        if rows.len() > self.records.get() || rows.iter().any(|(_, props)| props.is_none()) {
            return Err(StoreError::Conflict(
                "report snapshot exceeds the configured budget".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct ReportRead<'a> {
    pub operation: &'static str,
    pub parameters: &'a Value,
    pub budget: ReportBudget,
}

pub const RECONCILIATION_LIST: &str = "bank-reconciliation-list";
pub const RECONCILIATION_LATEST: &str = "bank-reconciliation-latest";
pub const CASH_FLOW: &str = "cash-flow";
pub const ACCOUNT_LEDGER: &str = "account-ledger";
pub const ACCOUNT_PERIOD_ACTIVITY: &str = "account-period-activity";
pub const ACCOUNT_POSTINGS: &str = "account-postings";
pub const LEDGER_INTEGRITY: &str = "ledger-integrity";
pub const LEDGER_CHECKPOINT_CANDIDATE: &str = "ledger-checkpoint-candidate";
pub const LEDGER_RECOVERY_READINESS: &str = "ledger-recovery-readiness";
pub const CLOSED_PERIODS: &str = "closed-periods";

pub(crate) struct ReportSelection<'a> {
    pub(crate) kinds: [Option<&'static str>; 4],
    pub(crate) account: Option<&'a str>,
    pub(crate) from: Option<&'a str>,
    pub(crate) until: Option<&'a str>,
    pub(crate) latest: bool,
}

impl<'a> ReportRead<'a> {
    pub(crate) fn selection(self) -> Result<ReportSelection<'a>, StoreError> {
        let field = |name| match self.parameters.get(name) {
            Some(value) => value
                .as_str()
                .map(Some)
                .ok_or_else(|| refused("invalid report selector")),
            None => Ok(None),
        };
        let mut selection = ReportSelection {
            kinds: [
                Some(LEDGER_ACCOUNT.label),
                Some(JOURNAL_ENTRY.label),
                Some(JOURNAL_LINE.label),
                None,
            ],
            account: None,
            from: None,
            until: None,
            latest: false,
        };
        match self.operation {
            "general-ledger"
            | "trial-balance"
            | "income-statement"
            | "balance-sheet"
            | ACCOUNT_LEDGER
            | ACCOUNT_PERIOD_ACTIVITY
            | ACCOUNT_POSTINGS
            | crate::protected_reconciliation::CREATE_RECONCILIATION => {}
            LEDGER_INTEGRITY | LEDGER_CHECKPOINT_CANDIDATE | LEDGER_RECOVERY_READINESS => {
                selection.kinds = [
                    Some(JOURNAL_ENTRY.label),
                    Some(JOURNAL_LINE.label),
                    None,
                    None,
                ]
            }
            CASH_FLOW => selection.kinds[3] = Some(CASH_BANK_ACCOUNT.label),
            CLOSED_PERIODS => {
                selection.kinds = [Some(crate::CLOSED_PERIOD.label), None, None, None]
            }
            RECONCILIATION_LIST | RECONCILIATION_LATEST => {
                selection.kinds = [Some(BANK_RECONCILIATION.label), None, None, None];
                selection.account = field("bank_account")?;
                selection.from = field("start_date")?;
                selection.until = field("end_date")?;
                selection.latest = self.operation == RECONCILIATION_LATEST;
                if selection.latest
                    && (selection.account.is_none_or(str::is_empty)
                        || selection.from.is_some()
                        || selection.until.is_some())
                {
                    return Err(refused("latest reconciliation requires one bank account"));
                }
            }
            _ => return Err(refused("unsupported snapshot report")),
        }
        Ok(selection)
    }

    pub fn accepts_kind(self, kind: &str) -> Result<bool, StoreError> {
        Ok(self
            .selection()?
            .kinds
            .into_iter()
            .flatten()
            .any(|allowed| allowed == kind))
    }

    pub fn canonical(self) -> Vec<u8> {
        json!([
            "vimbai.protected-report.v1",
            self.operation,
            self.parameters,
            self.budget.records.get(),
            self.budget.bytes.get(),
        ])
        .to_string()
        .into_bytes()
    }
}
