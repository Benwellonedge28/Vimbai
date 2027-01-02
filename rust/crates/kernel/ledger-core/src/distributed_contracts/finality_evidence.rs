//! An entry is final only when its owner says so, at the grade asked for. That a copy reached a replica, or that a message was delivered,
//! is not finality.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FinalityGrade {
    Delivered,
    Replicated,
    OwnerCommitted,
}

pub fn is_final(seen: FinalityGrade, needed: FinalityGrade) -> bool {
    seen >= needed && seen == FinalityGrade::OwnerCommitted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delivery_and_replication_are_not_finality() {
        assert!(!is_final(
            FinalityGrade::Delivered,
            FinalityGrade::Delivered
        ));
        assert!(!is_final(
            FinalityGrade::Replicated,
            FinalityGrade::Replicated
        ));
        assert!(is_final(
            FinalityGrade::OwnerCommitted,
            FinalityGrade::OwnerCommitted
        ));
    }
}
