//! Supplier settlements: the payment evidence admitted and its later application are distinct. When the bank's finality is
//! unknown it stays pending and is not submitted again.

#[derive(Debug, PartialEq, Eq)]
pub enum Settlement {
    Pending,
    Final,
    Applied(String),
}

pub fn settlement(bank_final: Option<bool>, application: Option<&str>) -> Settlement {
    match (bank_final, application) {
        (Some(true), Some(application)) => Settlement::Applied(application.into()),
        (Some(true), None) => Settlement::Final,
        _ => Settlement::Pending,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_finality_stays_pending() {
        assert_eq!(settlement(None, Some("al-1")), Settlement::Pending);
        assert_eq!(settlement(Some(true), None), Settlement::Final);
    }
}
