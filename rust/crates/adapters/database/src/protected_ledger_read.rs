//! Exact read commands used by the native protected ledger providers.

use serde_json::json;

use crate::{read::refused, RecordKind, StoreError, JOURNAL_ENTRY, LEDGER_ACCOUNT};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum LedgerResource {
    Journal,
    Account,
}

impl LedgerResource {
    pub fn resource_type(self) -> &'static str {
        match self {
            Self::Journal => "journal",
            Self::Account => "account",
        }
    }

    pub(crate) fn kind(self) -> RecordKind {
        match self {
            Self::Journal => JOURNAL_ENTRY,
            Self::Account => LEDGER_ACCOUNT,
        }
    }
}

#[derive(Clone, Copy)]
pub struct LedgerRead<'a> {
    pub resource: LedgerResource,
    pub target: Option<&'a str>,
    pub after: Option<&'a str>,
    pub start_date: Option<&'a str>,
    pub end_date: Option<&'a str>,
    pub row_probe: usize,
    pub line_probe: Option<usize>,
}

impl LedgerRead<'_> {
    pub fn action(&self) -> &'static str {
        if self.target.is_some() {
            "read"
        } else {
            "list"
        }
    }

    pub fn canonical(&self) -> Vec<u8> {
        json!([
            "vimbai.protected-ledger-read.v1",
            self.resource.resource_type(),
            self.action(),
            self.target,
            self.after,
            self.start_date,
            self.end_date,
            self.row_probe,
            self.line_probe,
        ])
        .to_string()
        .into_bytes()
    }

    pub(crate) fn limits(&self) -> Result<(i64, Option<i64>), StoreError> {
        let invalid = || refused("protected ledger read budget is invalid");
        let count = i64::try_from(self.row_probe).map_err(|_| invalid())?;
        let lines = self
            .line_probe
            .map(i64::try_from)
            .transpose()
            .map_err(|_| invalid())?;
        let wants_lines = self.resource == LedgerResource::Journal && self.target.is_some();
        if count <= 0
            || lines.is_some_and(|value| value < 2)
            || lines.is_some() != wants_lines
            || (self.target.is_some() && count != 2)
        {
            return Err(invalid());
        }
        Ok((count, lines))
    }
}
