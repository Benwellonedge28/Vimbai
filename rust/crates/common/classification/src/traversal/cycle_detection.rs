//! Finding a category that would be broader than itself.

use std::collections::BTreeMap;

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::identity::ConceptId;
use crate::ClassificationError;

/// Depth first, without recursion, so a deep scheme cannot exhaust the stack.
pub(crate) fn find_cycle(
    next: &BTreeMap<&ConceptId, Vec<&ConceptId>>,
    budget: &mut WorkBudget,
) -> Result<(), ClassificationError> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Open,
        Done,
    }
    let mut marks: BTreeMap<&ConceptId, Mark> = BTreeMap::new();
    for &start in next.keys() {
        if marks.contains_key(start) {
            continue;
        }
        let mut stack: Vec<(&ConceptId, usize)> = vec![(start, 0)];
        marks.insert(start, Mark::Open);
        while let Some(&mut (concept, ref mut at)) = stack.last_mut() {
            budget.charge(WorkCost::work(1))?;
            let onward = next.get(concept).map_or(&[][..], Vec::as_slice);
            if let Some(&target) = onward.get(*at) {
                *at += 1;
                match marks.get(target) {
                    Some(Mark::Open) => {
                        let from = stack
                            .iter()
                            .position(|(one, _)| *one == target)
                            .unwrap_or(0);
                        let mut cycle: Vec<String> = stack[from..]
                            .iter()
                            .map(|(one, _)| one.to_string())
                            .collect();
                        cycle.push(target.to_string());
                        return Err(ClassificationError::Cycle(cycle));
                    }
                    Some(Mark::Done) => {}
                    None => {
                        marks.insert(target, Mark::Open);
                        stack.push((target, 0));
                    }
                }
            } else {
                marks.insert(concept, Mark::Done);
                stack.pop();
            }
        }
    }
    Ok(())
}
