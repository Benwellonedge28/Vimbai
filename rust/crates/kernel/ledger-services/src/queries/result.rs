//! A query's answer: its rows, the cut they were read at and the coverage. A row count alone is not an answer.

use vimbai_common::Money;

use crate::foundation::completeness::Completeness;
use crate::journal_read::journal_reader::{JournalRecord, LineRecord};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub entry: String,
    pub line: u32,
    pub day: String,
    pub account: String,
    pub currency: String,
    pub debit: Money,
    pub credit: Money,
    pub source: String,
    pub transaction: Option<String>,
}

impl Row {
    pub fn of(entry: &JournalRecord, line: &LineRecord) -> Self {
        Self {
            entry: entry.reference.id.clone(),
            line: line.ordinal,
            day: entry.effective.clone(),
            account: line.account.clone(),
            currency: line.currency.clone(),
            debit: line.debit.clone(),
            credit: line.credit.clone(),
            source: entry.source.module.clone(),
            transaction: entry.transaction.clone(),
        }
    }

    /// The stable order: day, entry, line.
    pub fn key(&self) -> (String, String, u32) {
        (self.day.clone(), self.entry.clone(), self.line)
    }

    pub fn net(&self) -> Money {
        self.debit.minus(&self.credit)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryResult {
    pub cut: u64,
    pub rows: Vec<Row>,
    pub coverage: Completeness,
}
