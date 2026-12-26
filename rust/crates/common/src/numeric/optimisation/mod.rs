//! The smallest or largest answer a formula can give, with proof that there is no better one.

mod constraints;
mod objective;
mod search;
mod termination;

pub use constraints::{assess_constraints, Constraint, Feasibility, Relation};
pub use objective::{evaluate_objective, Direction, Objective, RangeFunction};
pub use search::{search, OptimisationProblem, SearchOutcome, SearchReport};
pub use termination::{
    assess_termination, OptimisationState, TerminationDecision, TerminationPolicy,
};
