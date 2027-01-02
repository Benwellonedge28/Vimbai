//! Reimbursing employees: the claim, the approved liability, the evidence of payment and the journal are separate. A vendor
//! paid directly is not an employee reimbursement, and an unverified payment leaves the liability outstanding.

#[derive(Debug, PartialEq, Eq)]
pub enum Reimbursement {
    NotApplicable,
    Claimed,
    Owed,
    Paid,
}

pub fn state(paid_by_employee: bool, approved: bool, payment_verified: bool) -> Reimbursement {
    match (paid_by_employee, approved, payment_verified) {
        (false, _, _) => Reimbursement::NotApplicable,
        (true, false, _) => Reimbursement::Claimed,
        (true, true, false) => Reimbursement::Owed,
        (true, true, true) => Reimbursement::Paid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unverified_payment_leaves_it_owed() {
        assert_eq!(state(true, true, false), Reimbursement::Owed);
        assert_eq!(state(false, true, true), Reimbursement::NotApplicable);
    }
}
