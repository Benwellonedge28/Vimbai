//! What a language holds: its name in itself, the language it falls back to, and how it writes numbers.

use crate::locales::LocaleId;
use crate::InternationalisationError;

/// Where a currency's code stands beside an amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodePlacement {
    /// `USD 1,234.50`
    Before,
    /// `1 234,50 USD`
    After,
}

/// How a language writes a number. Grouping sizes are counted from the decimal point: 3 then 3 gives `1,234,567`; 3 then 2 gives
/// `12,34,567`. A number with fewer whole digits than `minimum_grouping` plus the first group is written without a separator, so
/// Spanish writes `1234` and `12.345`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberSymbols {
    pub decimal: char,
    pub group: char,
    pub minus: char,
    pub primary_group: u8,
    pub secondary_group: u8,
    pub minimum_grouping: u8,
    pub code: CodePlacement,
}

/// One language as the register holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocaleDefinition {
    pub id: LocaleId,
    /// Its name as its own speakers write it, so a person can find it in a list in any language.
    pub own_name: String,
    /// The language it falls back to when it holds no word or rule of its own. Only the root language has none.
    pub parent: Option<LocaleId>,
    /// None when it writes numbers as its parent does.
    pub numbers: Option<NumberSymbols>,
}

impl NumberSymbols {
    pub fn new(
        decimal: char,
        group: char,
        grouping: (u8, u8),
        minimum_grouping: u8,
        code: CodePlacement,
    ) -> Result<Self, InternationalisationError> {
        if decimal == group
            || decimal.is_ascii_digit()
            || group.is_ascii_digit()
            || grouping.0 == 0
            || grouping.1 == 0
            || minimum_grouping == 0
        {
            return Err(InternationalisationError::Definition(format!(
                "a language cannot write the decimal point as {decimal:?} and group digits with {group:?} in groups of {} and {}",
                grouping.0, grouping.1
            )));
        }
        Ok(Self {
            decimal,
            group,
            minus: '-',
            primary_group: grouping.0,
            secondary_group: grouping.1,
            minimum_grouping,
            code,
        })
    }
}
