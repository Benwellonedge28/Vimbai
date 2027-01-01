//! The one encoder. A field is its number (2 bytes), its type (1 byte), its length (8 bytes), then its value, all big-endian, so no two
//! different records share bytes. A list's value is its item count (8 bytes) and its items, each a field numbered zero.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::foundation::errors::LedgerError;

pub const TEXT: u8 = 1;
pub const NUMBER: u8 = 2;
pub const LIST: u8 = 3;
pub const AMOUNT: u8 = 4;
pub const IDENTIFIER: u8 = 5;
pub const DATE: u8 = 6;
pub const ABSENT: u8 = 7;
pub const RAW: u8 = 8;
pub const RECORD: u8 = 9;

/// Framed bytes built inside the caller's budget; each byte written is charged, and running out stops with no bytes kept.
pub struct Encoder<'a> {
    out: Vec<u8>,
    budget: &'a mut WorkBudget,
}

impl<'a> Encoder<'a> {
    pub fn new(budget: &'a mut WorkBudget) -> Self {
        Self {
            out: Vec::new(),
            budget,
        }
    }

    fn put(&mut self, number: u16, kind: u8, value: &[u8]) -> Result<(), LedgerError> {
        self.budget
            .charge(WorkCost {
                work: 1 + value.len() as u64,
                bytes: 11 + value.len() as u64,
            })
            .map_err(|_| LedgerError::BudgetExhausted)?;
        self.out.extend_from_slice(&number.to_be_bytes());
        self.out.push(kind);
        self.out
            .extend_from_slice(&(value.len() as u64).to_be_bytes());
        self.out.extend_from_slice(value);
        Ok(())
    }

    pub fn text(&mut self, number: u16, value: &str) -> Result<(), LedgerError> {
        self.put(number, TEXT, value.as_bytes())
    }

    /// Absent and empty are different: nothing is written as `ABSENT` with no value, an empty text as `TEXT` with length zero.
    pub fn optional_text(&mut self, number: u16, value: Option<&str>) -> Result<(), LedgerError> {
        match value {
            Some(text) => self.text(number, text),
            None => self.put(number, ABSENT, &[]),
        }
    }

    pub fn number(&mut self, number: u16, value: u64) -> Result<(), LedgerError> {
        self.put(number, NUMBER, &value.to_be_bytes())
    }

    pub fn amount(&mut self, number: u16, six_places: &str) -> Result<(), LedgerError> {
        self.put(number, AMOUNT, six_places.as_bytes())
    }

    pub fn identifier(&mut self, number: u16, kind: u8, text: &str) -> Result<(), LedgerError> {
        let mut value = vec![kind];
        value.extend_from_slice(text.as_bytes());
        self.put(number, IDENTIFIER, &value)
    }

    pub fn date(&mut self, number: u16, iso: &str) -> Result<(), LedgerError> {
        self.put(number, DATE, iso.as_bytes())
    }

    pub fn raw(&mut self, number: u16, value: &[u8]) -> Result<(), LedgerError> {
        self.put(number, RAW, value)
    }

    /// A nested record, built by `fill` in its own encoder sharing this budget.
    pub fn record(
        &mut self,
        number: u16,
        fill: impl FnOnce(&mut Encoder<'_>) -> Result<(), LedgerError>,
    ) -> Result<(), LedgerError> {
        let inner = {
            let mut nested = Encoder::new(self.budget);
            fill(&mut nested)?;
            nested.out
        };
        self.put(number, RECORD, &inner)
    }

    /// A list of records, in the order given.
    pub fn list<T>(
        &mut self,
        number: u16,
        items: &[T],
        mut each: impl FnMut(&mut Encoder<'_>, &T) -> Result<(), LedgerError>,
    ) -> Result<(), LedgerError> {
        let inner = {
            let mut nested = Encoder::new(self.budget);
            nested
                .out
                .extend_from_slice(&(items.len() as u64).to_be_bytes());
            for item in items {
                nested.record(0, |one| each(one, item))?;
            }
            nested.out
        };
        self.put(number, LIST, &inner)
    }

    pub fn finish(self) -> Vec<u8> {
        self.out
    }
}
