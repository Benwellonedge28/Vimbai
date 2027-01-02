//! What a walk of the history costs under a budget. Run with `cargo bench -p vimbai-ledger-core --bench resource_consumption`. A budget
//! too small for the history gives an incomplete result, never a pass over the part that was read.

#![forbid(unsafe_code)]

use std::time::Instant;

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::resource_management::streaming_budget::stream;
use vimbai_ledger_core::resource_management::validation_cost::CheckOutcome;

fn main() {
    let cost = WorkCost {
        work: 10,
        bytes: 10,
    };
    for pages in [1_000usize, 100_000] {
        let started = Instant::now();
        let mut budget = WorkBudget::new(WorkCost {
            work: 10 * pages as u64,
            bytes: 10 * pages as u64,
        });
        let full = stream(pages, cost, &mut budget);
        assert!(full.resume_at.is_none());
        let mut short = WorkBudget::new(WorkCost {
            work: 5 * pages as u64,
            bytes: 5 * pages as u64,
        });
        let part = stream(pages, cost, &mut short);
        assert_eq!(part.resume_at, Some(pages / 2));
        assert_eq!(
            part.pages
                .iter()
                .filter(|one| **one == CheckOutcome::NotRun)
                .count(),
            pages - pages / 2
        );
        println!(
            "{pages} pages: full and half budget in {:?}",
            started.elapsed()
        );
    }
}
