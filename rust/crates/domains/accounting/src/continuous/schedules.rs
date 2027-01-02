//! Accounting schedules: ordered candidates for work that is due, with overdue coverage shown. A scheduler running does
//! not mean a financial effect happened; only a journal receipt shows that.

pub mod accrual_schedule;
pub mod catch_up;
pub mod depreciation_schedule;
pub mod due_accounting;
pub mod remeasurement_schedule;
pub mod revenue_schedule;

#[derive(Debug, PartialEq, Eq)]
pub struct Coverage {
    pub confirmed: usize,
    pub pending: usize,
}

/// Occurrences with a journal receipt are confirmed; scheduler success alone is pending.
pub fn coverage(occurrences: &[(bool, bool)]) -> Coverage {
    let confirmed = occurrences.iter().filter(|(_, receipt)| *receipt).count();
    Coverage {
        confirmed,
        pending: occurrences.len() - confirmed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_success_is_not_a_posting() {
        assert_eq!(
            coverage(&[(true, true), (true, true), (true, false)]),
            Coverage {
                confirmed: 2,
                pending: 1
            }
        );
    }
}
