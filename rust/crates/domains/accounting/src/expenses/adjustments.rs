//! Adjusting an expense: an approved difference or reversal that names the original expense and journal, keeping where its
//! tax and allocation came from.

use vimbai_common::Money;

pub struct ExpenseAdjustment {
    pub expense: String,
    pub journal: String,
    pub delta: Money,
}

pub fn adjust(
    expense: &str,
    journal: Option<&str>,
    delta: &Money,
    approved: bool,
) -> Result<ExpenseAdjustment, String> {
    if !approved {
        return Err("The adjustment is not approved.".into());
    }
    Ok(ExpenseAdjustment {
        expense: expense.into(),
        journal: journal.ok_or("The original journal is not named.")?.into(),
        delta: delta.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adjustment_names_its_original() {
        assert!(adjust("exp-1", None, &Money::parse("-5").unwrap(), true).is_err());
        assert_eq!(
            adjust("exp-1", Some("je-3"), &Money::parse("-5").unwrap(), true)
                .unwrap()
                .journal,
            "je-3"
        );
    }
}
