//! Classifying opening balances: retained earnings, liabilities, inventory, assets and suspense are separate approved
//! treatments. A balance's sign alone never decides which.

#[derive(Debug, PartialEq, Eq)]
pub enum Treatment {
    RetainedEarnings,
    Liability,
    Inventory,
    Asset,
    Suspense,
}

pub fn classify(approved: Option<&str>, _is_credit: bool) -> Treatment {
    match approved {
        Some("retained earnings") => Treatment::RetainedEarnings,
        Some("liability") => Treatment::Liability,
        Some("inventory") => Treatment::Inventory,
        Some("asset") => Treatment::Asset,
        _ => Treatment::Suspense,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credit_is_not_automatically_a_liability() {
        assert_eq!(classify(None, true), Treatment::Suspense);
        assert_eq!(
            classify(Some("retained earnings"), true),
            Treatment::RetainedEarnings
        );
    }
}
