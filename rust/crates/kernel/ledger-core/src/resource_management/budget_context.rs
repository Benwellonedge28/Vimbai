//! The budget a caller gives a check, with the reason it was set, such as a phone's limit or a server request's. The reason is reported;
//! it never changes what the check decides.

use vimbai_common::validation::{WorkBudget, WorkCost};

pub struct BudgetContext {
    pub reason: &'static str,
    pub limit: WorkCost,
    pub budget: WorkBudget,
}

impl BudgetContext {
    pub fn new(reason: &'static str, limit: WorkCost) -> Self {
        Self {
            reason,
            limit,
            budget: WorkBudget::new(limit),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_carries_its_reason_and_its_limit() {
        let context = BudgetContext::new(
            "phone",
            WorkCost {
                work: 10,
                bytes: 10,
            },
        );
        assert_eq!(context.reason, "phone");
        assert_eq!(context.budget.work_left(), context.limit.work);
    }
}
