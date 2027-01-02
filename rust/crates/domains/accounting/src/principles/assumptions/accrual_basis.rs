//! The accrual basis: a fact is recognised in the period of its obligation or performance date, whenever cash moves. The
//! settlement date is kept separately; a changed service date is a linked correction.

use vimbai_common::dates;

pub struct Dated {
    pub performed_on: String,
    pub settled_on: Option<String>,
}

/// The month an item belongs to on the accrual basis.
pub fn period(item: &Dated) -> Option<String> {
    dates::month_of(&item.performed_on)
}

/// Moving the service date makes a correction that points at the original, never an edit.
pub fn correct_service_date(original_id: &str, new_date: &str) -> (String, String) {
    (format!("{original_id}/corrected"), new_date.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_january_service_paid_in_february_is_january() {
        let invoice = Dated {
            performed_on: "2027-01-20".into(),
            settled_on: Some("2027-02-10".into()),
        };
        assert_eq!(period(&invoice).as_deref(), Some("2027-01"));
        assert_eq!(invoice.settled_on.as_deref(), Some("2027-02-10"));
        assert_eq!(
            correct_service_date("inv-1", "2027-01-25").0,
            "inv-1/corrected"
        );
    }
}
