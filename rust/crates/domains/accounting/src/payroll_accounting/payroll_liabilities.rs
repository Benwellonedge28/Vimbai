//! Payroll liabilities: accrued, due, remitted and reconciled are tracked separately, by beneficiary and currency. A
//! liability of USD 20 with no allocation record has an unknown application.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Accrued,
    Due,
    Remitted,
    Reconciled,
}

pub fn advance(current: Status, evidence_for: Status) -> Status {
    if evidence_for > current {
        evidence_for
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_moves_only_on_evidence() {
        assert_eq!(advance(Status::Due, Status::Remitted), Status::Remitted);
        assert_eq!(advance(Status::Remitted, Status::Due), Status::Remitted);
    }
}
