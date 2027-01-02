//! Accounting dimensions: versioned attributes on ledger lines and reports. A dimension grants no rights and creates no
//! domain entity. Assigned, explicitly unassigned and unavailable are three different answers.

pub mod aggregation;
pub mod allocation;
pub mod classification;
pub mod departments;
pub mod funds;
pub mod projects;
pub mod segments;

/// What a line says about one dimension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Assigned { id: String, edition: u32 },
    Unassigned,
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_answers_stay_distinct() {
        let values = [
            Value::Assigned {
                id: "D1".into(),
                edition: 4,
            },
            Value::Unassigned,
            Value::Unavailable,
        ];
        assert_ne!(values[1], values[2]);
    }
}
