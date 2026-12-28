//! When a search is over, and why.

use crate::errors::CommonError;
use crate::numeric::approximation::{Enclosure, Tolerance};
use crate::validation::{WorkBudget, WorkCost};

/// When to stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminationPolicy {
    /// How close together the ends of the best answer have to be.
    pub tolerance: Tolerance,
    pub most_steps: u64,
    /// How many steps may pass without a better answer or a narrower one.
    pub most_steps_without_gain: u64,
}

/// How far a search has come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptimisationState {
    pub steps: u64,
    pub steps_without_gain: u64,
    /// The ends the best possible answer lies between, once a point that meets the conditions is known.
    pub best: Option<Enclosure>,
    /// Whether any part is left where such a point could be.
    pub anything_left: bool,
}

/// Running out of budget and being cancelled are not here. They are errors, and say nothing about the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerminationDecision {
    Continue,
    /// The answer is as close as was asked. It is the only decision that says so.
    Converged,
    /// No part is left and no point met the conditions, so there is none.
    Infeasible,
    TooManySteps,
    NoGain,
}

pub fn assess_termination(
    state: &OptimisationState,
    policy: &TerminationPolicy,
    budget: &mut WorkBudget,
) -> Result<TerminationDecision, CommonError> {
    budget.charge(WorkCost::work(1))?;
    if let Some(best) = &state.best {
        if policy.tolerance.accepts(best, budget)? {
            return Ok(TerminationDecision::Converged);
        }
    } else if !state.anything_left {
        return Ok(TerminationDecision::Infeasible);
    }
    Ok(if state.steps >= policy.most_steps {
        TerminationDecision::TooManySteps
    } else if state.steps_without_gain >= policy.most_steps_without_gain {
        TerminationDecision::NoGain
    } else {
        TerminationDecision::Continue
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::approximation::tests::{between, budget, d};

    pub fn within(absolute: &str) -> TerminationPolicy {
        TerminationPolicy {
            tolerance: Tolerance::new(d(absolute), d("0")).expect("not negative"),
            most_steps: 500,
            most_steps_without_gain: 100,
        }
    }

    #[test]
    fn each_reason_to_stop_has_its_own_name() {
        use TerminationDecision::*;
        let decided = |steps, steps_without_gain, best, anything_left| {
            let state = OptimisationState {
                steps,
                steps_without_gain,
                best,
                anything_left,
            };
            assess_termination(&state, &within("0.1"), &mut budget()).expect("decided")
        };
        let (wide, narrow) = (between("1", "2"), between("1", "1.05"));
        assert_eq!(decided(3, 0, Some(wide.clone()), true), Continue);
        assert_eq!(decided(3, 0, Some(narrow.clone()), true), Converged);
        assert_eq!(decided(500, 0, Some(narrow), true), Converged);
        assert_eq!(decided(500, 0, Some(wide.clone()), true), TooManySteps);
        assert_eq!(decided(200, 100, Some(wide), true), NoGain);
        assert_eq!(decided(3, 0, None, true), Continue);
        assert_eq!(decided(3, 0, None, false), Infeasible);
    }

    #[test]
    fn having_nothing_to_spend_is_never_an_answer() {
        let state = OptimisationState {
            steps: 0,
            steps_without_gain: 0,
            best: Some(between("1", "1")),
            anything_left: false,
        };
        let mut nothing = WorkBudget::new(WorkCost::default());
        let refused = assess_termination(&state, &within("0.1"), &mut nothing);
        assert_eq!(refused, Err(ResourceError::WorkExceeded.into()));

        let none = TerminationPolicy {
            most_steps: 0,
            ..within("0.1")
        };
        let open = OptimisationState {
            best: Some(between("1", "2")),
            ..state
        };
        let decided = assess_termination(&open, &none, &mut budget());
        assert_eq!(decided, Ok(TerminationDecision::TooManySteps));
    }
}
