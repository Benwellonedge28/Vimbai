//! Looking for the best answer by cutting up the ranges and leaving out the parts that cannot hold it.
//!
//! A part is left out only when its range of answers proves that nothing in it meets the conditions or beats what is already
//! known. So when the search ends the answer is proven, also for a formula with many valleys. It suits a few numbers at a
//! time: each further number makes it much longer.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::{
    assess_constraints, assess_termination, evaluate_objective, Constraint, Direction, Feasibility,
    Objective, OptimisationState, TerminationDecision, TerminationPolicy,
};
use crate::errors::{CommonError, ValidationError};
use crate::numeric::approximation::{near_middle, Enclosure, Method};
use crate::numeric::decimal::{compare_decimal, Decimal};
use crate::validation::{WorkBudget, WorkCost};

pub struct OptimisationProblem<'a> {
    pub objective: Objective<'a>,
    pub constraints: Vec<Constraint<'a>>,
    /// The lowest and the highest value of each number. The search does not look outside them.
    pub ranges: Vec<(Decimal, Decimal)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchOutcome {
    /// The best answer there is lies in `value`, and `place` gives one in it.
    Best {
        place: Vec<Decimal>,
        value: Enclosure,
    },
    /// The best point found so far, and the ends the best answer lies between. They are further apart than was asked.
    Candidate {
        place: Vec<Decimal>,
        value: Enclosure,
        stopped: TerminationDecision,
    },
    /// It is proven that no point meets the conditions.
    Infeasible,
    /// No point that meets the conditions was found, and it is not proven that there is none.
    Unresolved { stopped: TerminationDecision },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReport {
    /// Which version of the formula was used.
    pub edition: String,
    pub steps: u64,
    pub outcome: SearchOutcome,
}

/// A part that is still open. The one with the lowest possible answer is taken first, and the oldest of those.
type Part = Reverse<(Decimal, u64, Region)>;

/// A range for each number. Where one of them stands in the queue is decided before it is looked at.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Region(Vec<Enclosure>);

impl Ord for Region {
    fn cmp(&self, _: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}

impl PartialOrd for Region {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Find the best answer. `initial` is a point to try first; a good one saves work, and it changes nothing else. An empty one
/// is skipped.
pub fn search(
    problem: &OptimisationProblem,
    initial: &[Decimal],
    policy: &TerminationPolicy,
    budget: &mut WorkBudget,
) -> Result<SearchReport, CommonError> {
    let mut whole = Vec::new();
    for (lowest, highest) in &problem.ranges {
        let range = Enclosure::new(lowest.clone(), highest.clone(), Method::Interval1, budget)?;
        whole.push(range);
    }
    if whole.is_empty() || !(initial.is_empty() || initial.len() == whole.len()) {
        return Err(ValidationError::Conflict.into());
    }
    let mut work = Search {
        problem,
        best: None,
        open: BinaryHeap::new(),
        made: 0,
    };
    let mut inside = !initial.is_empty();
    for (value, range) in initial.iter().zip(&whole) {
        inside = inside && range.contains(value, budget)?;
    }
    if inside {
        work.try_point(initial.to_vec(), budget)?;
    }
    work.add(whole, budget)?;

    let mut steps = 0;
    let mut steps_without_gain = 0;
    let mut last: Option<Enclosure> = None;
    let (stopped, best) = loop {
        let best = work.best_between(budget)?;
        steps_without_gain = if best == last {
            steps_without_gain + 1
        } else {
            0
        };
        last.clone_from(&best);
        let state = OptimisationState {
            steps,
            steps_without_gain,
            best,
            anything_left: !work.open.is_empty(),
        };
        match assess_termination(&state, policy, budget)? {
            TerminationDecision::Continue => {}
            stopped => break (stopped, state.best),
        }
        if !work.step(budget)? {
            // the part cannot be cut any smaller
            break (TerminationDecision::NoGain, state.best);
        }
        steps += 1;
    };
    let value = match (best, problem.objective.direction) {
        (Some(value), Direction::Largest) => Some(value.negated()),
        (value, _) => value,
    };
    let outcome = match (work.best, value) {
        (Some((place, _)), Some(value)) if stopped == TerminationDecision::Converged => {
            SearchOutcome::Best { place, value }
        }
        (Some((place, _)), Some(value)) => SearchOutcome::Candidate {
            place,
            value,
            stopped,
        },
        _ if stopped == TerminationDecision::Infeasible => SearchOutcome::Infeasible,
        _ => SearchOutcome::Unresolved { stopped },
    };
    Ok(SearchReport {
        edition: problem.objective.edition.clone(),
        steps,
        outcome,
    })
}

/// Everything in here looks for the smallest answer. For the largest the answers are turned round first.
struct Search<'a> {
    problem: &'a OptimisationProblem<'a>,
    /// The best point so far that meets the conditions, and its answer.
    best: Option<(Vec<Decimal>, Enclosure)>,
    open: BinaryHeap<Part>,
    made: u64,
}

impl Search<'_> {
    fn turned(&self, answer: Enclosure) -> Enclosure {
        match self.problem.objective.direction {
            Direction::Smallest => answer,
            Direction::Largest => answer.negated(),
        }
    }

    /// The best answer cannot be below the lowest open part, nor above the best point.
    fn best_between(&self, budget: &mut WorkBudget) -> Result<Option<Enclosure>, CommonError> {
        let Some((_, best)) = &self.best else {
            return Ok(None);
        };
        let mut lower = best.lower();
        if let Some(Reverse((floor, _, _))) = self.open.peek() {
            if compare_decimal(floor, lower, budget)?.is_lt() {
                lower = floor;
            }
        }
        let best = Enclosure::new(
            lower.clone(),
            best.upper().clone(),
            Method::Interval1,
            budget,
        )?;
        Ok(Some(best))
    }

    /// Keep a point if it meets the conditions and beats the best so far.
    fn try_point(&mut self, at: Vec<Decimal>, budget: &mut WorkBudget) -> Result<(), CommonError> {
        let point: Vec<Enclosure> = at.iter().cloned().map(Enclosure::exact).collect();
        if assess_constraints(&self.problem.constraints, &point, budget)? != Feasibility::Met {
            return Ok(());
        }
        let answer = self.turned(evaluate_objective(&self.problem.objective, &at, budget)?);
        if self.beats(answer.upper(), budget)? {
            self.best = Some((at, answer));
        }
        Ok(())
    }

    /// Whether an answer is below the best so far.
    fn beats(&self, answer: &Decimal, budget: &mut WorkBudget) -> Result<bool, CommonError> {
        Ok(match &self.best {
            None => true,
            Some((_, best)) => compare_decimal(answer, best.upper(), budget)?.is_lt(),
        })
    }

    /// Look at a part: leave it out if it proves useless, and otherwise try three points in it and keep it for later.
    fn add(&mut self, region: Vec<Enclosure>, budget: &mut WorkBudget) -> Result<(), CommonError> {
        if assess_constraints(&self.problem.constraints, &region, budget)? == Feasibility::Broken {
            return Ok(());
        }
        let answers = self.turned((self.problem.objective.function)(&region, budget)?);
        if !self.beats(answers.lower(), budget)? {
            return Ok(());
        }
        let mut middle = Vec::new();
        for range in &region {
            middle.push(if range.lower() == range.upper() {
                range.lower().clone()
            } else {
                near_middle(range, budget)?
            });
        }
        let ends =
            |end: fn(&Enclosure) -> &Decimal| region.iter().map(|r| end(r).clone()).collect();
        for point in [ends(Enclosure::lower), middle, ends(Enclosure::upper)] {
            self.try_point(point, budget)?;
        }
        // finding its place in the queue takes at most 64 comparisons of short numbers, there and back
        budget.charge(WorkCost {
            work: 128,
            bytes: room(&region),
        })?;
        self.made += 1;
        let part = (answers.lower().clone(), self.made, Region(region));
        self.open.push(Reverse(part));
        Ok(())
    }

    /// Cut the most promising part in two along its widest range. `false` when it is a single point.
    fn step(&mut self, budget: &mut WorkBudget) -> Result<bool, CommonError> {
        let Some(Reverse((_, _, Region(region)))) = self.open.pop() else {
            return Ok(false);
        };
        let mut widest: Option<(usize, Decimal)> = None;
        for (place, range) in region.iter().enumerate() {
            let width = range.width(budget)?;
            let wider = match &widest {
                None => !width.is_zero(),
                Some((_, so_far)) => compare_decimal(&width, so_far, budget)?.is_gt(),
            };
            if wider {
                widest = Some((place, width));
            }
        }
        let Some((place, _)) = widest else {
            return Ok(false);
        };
        let range = &region[place];
        let middle = near_middle(range, budget)?;
        for (lower, upper) in [
            (range.lower().clone(), middle.clone()),
            (middle, range.upper().clone()),
        ] {
            let mut half = region.clone();
            half[place] = Enclosure::new(lower, upper, Method::Interval1, budget)?;
            self.add(half, budget)?;
        }
        budget.release(room(&region))?;
        Ok(true)
    }
}

fn room(region: &[Enclosure]) -> u64 {
    size_of_val(region) as u64
}

#[cfg(test)]
mod tests {
    use super::super::constraints::tests::is;
    use super::super::objective::tests::{away_from_two, smallest};
    use super::super::termination::tests::within;
    use super::super::Relation;
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::approximation::tests::{budget, d};

    fn one<'a>(
        objective: Objective<'a>,
        constraints: Vec<Constraint<'a>>,
        range: [&str; 2],
    ) -> OptimisationProblem<'a> {
        let [lowest, highest] = range.map(d);
        OptimisationProblem {
            objective,
            constraints,
            ranges: vec![(lowest, highest)],
        }
    }

    fn found(problem: &OptimisationProblem, policy: &TerminationPolicy) -> SearchOutcome {
        let report = search(problem, &[], policy, &mut budget()).expect("searched");
        assert_eq!(report.edition, "test-1");
        report.outcome
    }

    #[test]
    fn the_lowest_point_is_found_inside_and_at_the_end() {
        for (range, place, value) in [(["0", "4"], "2", "0"), (["0", "1"], "1", "1")] {
            let problem = one(smallest(&away_from_two), vec![], range);
            let SearchOutcome::Best {
                place: at,
                value: v,
            } = found(&problem, &within("0.0001"))
            else {
                panic!("proven");
            };
            assert_eq!(at, [d(place)]);
            assert_eq!(v.contains(&d(value), &mut budget()), Ok(true));
        }
    }

    #[test]
    fn a_condition_moves_the_best_point() {
        // no more than 1.3, which the cuts never hit exactly
        let limited = vec![is(Relation::AtMost, "1.3")];
        let problem = one(smallest(&away_from_two), limited, ["0", "4"]);
        let SearchOutcome::Best { place, value } = found(&problem, &within("0.001")) else {
            panic!("proven");
        };
        assert!(place[0] <= d("1.3") && place[0] > d("1.299"), "{place:?}");
        assert_eq!(value.contains(&d("0.49"), &mut budget()), Ok(true));
    }

    #[test]
    fn conditions_that_contradict_each_other_are_proven_to() {
        let both = vec![is(Relation::AtMost, "1"), is(Relation::AtLeast, "3")];
        let problem = one(smallest(&away_from_two), both, ["0", "4"]);
        assert_eq!(found(&problem, &within("0.1")), SearchOutcome::Infeasible);
    }

    #[test]
    fn the_deeper_of_two_valleys_is_found() {
        // (x^2 - 1)^2 + x / 10 has a valley near 1 and a deeper one near -1
        let valleys = |x: &[Enclosure], budget: &mut WorkBudget| {
            let around = x[0].squared(budget)?;
            let around = around.minus(&Enclosure::exact(d("1")), budget)?;
            let slope = x[0].times(&Enclosure::exact(d("0.1")), budget)?;
            around.squared(budget)?.plus(&slope, budget)
        };
        let problem = one(smallest(&valleys), vec![], ["-2", "2"]);
        // starting in the wrong valley changes nothing
        let report = search(&problem, &[d("1")], &within("0.0001"), &mut budget());
        let SearchOutcome::Best { place, value } = report.expect("searched").outcome else {
            panic!("proven");
        };
        assert!(place[0] < d("-1") && place[0] > d("-1.03"), "{place:?}");
        // at -1.0123 the answer is -0.100618...
        assert!(value.lower() < &d("-0.1006") && value.upper() > &d("-0.1007"));

        let short = TerminationPolicy {
            most_steps: 3,
            ..within("0.0001")
        };
        let SearchOutcome::Candidate { stopped, .. } = found(&problem, &short) else {
            panic!("not proven yet");
        };
        assert_eq!(stopped, TerminationDecision::TooManySteps);
    }

    #[test]
    fn the_largest_of_two_numbers_together() {
        // the largest x * y with x + y at most 10
        let product = |x: &[Enclosure], budget: &mut WorkBudget| x[0].times(&x[1], budget);
        let sum = |x: &[Enclosure], budget: &mut WorkBudget| x[0].plus(&x[1], budget);
        let problem = OptimisationProblem {
            objective: Objective {
                direction: Direction::Largest,
                ..smallest(&product)
            },
            constraints: vec![Constraint {
                function: &sum,
                relation: Relation::AtMost,
                limit: d("10"),
            }],
            ranges: vec![(d("0"), d("10")), (d("0"), d("10"))],
        };
        let SearchOutcome::Best { place, value } = found(&problem, &within("1")) else {
            panic!("proven");
        };
        assert_eq!(value.contains(&d("25"), &mut budget()), Ok(true));
        assert_eq!(place.len(), 2);
    }

    #[test]
    fn a_condition_no_cut_hits_is_not_called_impossible() {
        // a third cannot be written as a decimal, so no point ever meets it
        let three_times = |x: &[Enclosure], budget: &mut WorkBudget| {
            x[0].times(&Enclosure::exact(d("3")), budget)
        };
        let third = vec![Constraint {
            function: &three_times,
            relation: Relation::Equal,
            limit: d("1"),
        }];
        let problem = one(smallest(&away_from_two), third, ["0", "1"]);
        let stopped = TerminationDecision::NoGain;
        let outcome = found(&problem, &within("0.1"));
        assert_eq!(outcome, SearchOutcome::Unresolved { stopped });
    }

    #[test]
    fn an_empty_budget_or_a_wrong_start_gives_no_answer() {
        let problem = one(smallest(&away_from_two), vec![], ["0", "4"]);
        let mut small = WorkBudget::new(WorkCost {
            work: 200,
            bytes: 10_000,
        });
        assert_eq!(
            search(&problem, &[], &within("0"), &mut small),
            Err(ResourceError::WorkExceeded.into())
        );
        let two = [d("1"), d("1")];
        assert_eq!(
            search(&problem, &two, &within("1"), &mut budget()),
            Err(ValidationError::Conflict.into())
        );
    }
}
