//! A line as an old entry stored it, kept exactly as it was beside what could be read from it. Reading an old line cannot bring back
//! places that were never stored, and a line that cannot be read keeps its original text.

use crate::compatibility::amount_conversion::{from_legacy_number, LegacyAmount};
use crate::foundation::errors::LedgerError;

#[derive(Debug, PartialEq, Eq)]
pub struct LegacyLine {
    pub raw: serde_json::Value,
    pub debit: Result<LegacyAmount, LedgerError>,
    pub credit: Result<LegacyAmount, LedgerError>,
}

fn amount(raw: &serde_json::Value, field: &str) -> Result<LegacyAmount, LedgerError> {
    match raw.get(field) {
        Some(serde_json::Value::Number(number)) => from_legacy_number(number),
        Some(serde_json::Value::String(text)) => vimbai_common::Money::parse(text)
            .map(|amount| LegacyAmount {
                amount,
                places_lost: 0,
            })
            .map_err(|_| LedgerError::Unreadable {
                what: "an amount",
                said: text.clone(),
            }),
        _ => Err(LedgerError::Unreadable {
            what: "an amount",
            said: field.to_owned(),
        }),
    }
}

pub fn read_legacy_line(raw: &serde_json::Value) -> LegacyLine {
    LegacyLine {
        raw: raw.clone(),
        debit: amount(raw, "debit"),
        credit: amount(raw, "credit"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_line_keeps_its_original_text_whether_or_not_it_reads() {
        let raw = serde_json::json!({"debit": 12.5, "credit": "oops"});
        let line = read_legacy_line(&raw);
        assert_eq!(line.raw, raw);
        assert_eq!(
            line.debit.unwrap().amount,
            vimbai_common::Money::parse("12.5").unwrap()
        );
        assert!(line.credit.is_err());
    }
}
