//! The breaks a report saw are taken with its figures, at the same cut, not read again afterwards.

use crate::control_accounts::errors::record::BreakRecord;

pub fn open_at(breaks: &[BreakRecord], control: &str) -> Vec<String> {
    breaks
        .iter()
        .filter(|record| record.control.account == control && record.status.open())
        .map(|record| record.id.clone())
        .collect()
}
