//! Reading a long run in pages under a budget. When the budget runs out the stream stops at a page boundary and says where; the pages not
//! read are reported as not run, and no total is made from what was read.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::resource_management::validation_cost::CheckOutcome;

#[derive(Debug, PartialEq, Eq)]
pub struct StreamReport {
    pub pages: Vec<CheckOutcome>,
    pub resume_at: Option<usize>,
}

pub fn stream(pages: usize, cost_each: WorkCost, budget: &mut WorkBudget) -> StreamReport {
    let mut out = StreamReport {
        pages: Vec::new(),
        resume_at: None,
    };
    for at in 0..pages {
        if out.resume_at.is_none() && budget.charge(cost_each).is_err() {
            out.resume_at = Some(at);
        }
        out.pages.push(if out.resume_at.is_some() {
            CheckOutcome::NotRun
        } else {
            CheckOutcome::Passed
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_for_two_pages_reads_two_and_marks_the_third_not_run() {
        let mut budget = WorkBudget::new(WorkCost {
            work: 20,
            bytes: 20,
        });
        let report = stream(
            3,
            WorkCost {
                work: 10,
                bytes: 10,
            },
            &mut budget,
        );
        assert_eq!(
            report.pages,
            vec![
                CheckOutcome::Passed,
                CheckOutcome::Passed,
                CheckOutcome::NotRun
            ]
        );
        assert_eq!(report.resume_at, Some(2));
    }
}
