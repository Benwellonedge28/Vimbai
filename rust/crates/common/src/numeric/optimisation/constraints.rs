//! The conditions an answer has to meet.

use super::RangeFunction;
use crate::errors::CommonError;
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::{compare_decimal, Decimal};
use crate::validation::WorkBudget;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Relation {
    AtMost,
    Equal,
    AtLeast,
}

/// The formula has to be at most, equal to or at least the limit.
pub struct Constraint<'a> {
    pub function: &'a RangeFunction<'a>,
    pub relation: Relation,
    pub limit: Decimal,
}

/// Whether the conditions are met. There is no margin: a condition that is missed by a hair is missed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feasibility {
    /// Everywhere in the range.
    Met,
    /// Nowhere in the range.
    Broken,
    /// In some places only, or it cannot be told.
    Unclear,
}

/// Check every condition for a range of each number, or for one point when both ends are the same. One broken condition is
/// enough to break them all. Without conditions they are met.
pub fn assess_constraints(
    constraints: &[Constraint],
    at: &[Enclosure],
    budget: &mut WorkBudget,
) -> Result<Feasibility, CommonError> {
    let mut all = Feasibility::Met;
    for constraint in constraints {
        let range = (constraint.function)(at, budget)?;
        let lower = compare_decimal(range.lower(), &constraint.limit, budget)?;
        let upper = compare_decimal(range.upper(), &constraint.limit, budget)?;
        let (met, broken) = match constraint.relation {
            Relation::AtMost => (upper.is_le(), lower.is_gt()),
            Relation::AtLeast => (lower.is_ge(), upper.is_lt()),
            Relation::Equal => (
                lower.is_eq() && upper.is_eq(),
                lower.is_gt() || upper.is_lt(),
            ),
        };
        if broken {
            return Ok(Feasibility::Broken);
        }
        if !met {
            all = Feasibility::Unclear;
        }
    }
    Ok(all)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::numeric::approximation::tests::{between, budget, d};

    pub fn first(x: &[Enclosure], _: &mut WorkBudget) -> Result<Enclosure, CommonError> {
        Ok(x[0].clone())
    }

    pub fn is(relation: Relation, limit: &str) -> Constraint<'static> {
        Constraint {
            function: &first,
            relation,
            limit: d(limit),
        }
    }

    #[test]
    fn a_range_across_the_limit_is_neither_met_nor_broken() {
        use Feasibility::*;
        use Relation::*;
        let check = |relation, at: Enclosure| {
            assess_constraints(&[is(relation, "2")], &[at], &mut budget()).expect("checked")
        };
        assert_eq!(check(AtMost, Enclosure::exact(d("3"))), Broken);
        assert_eq!(check(AtMost, between("1", "2")), Met);
        assert_eq!(check(AtMost, between("1.9", "2.1")), Unclear);
        assert_eq!(check(AtLeast, between("1.9", "2.1")), Unclear);
        assert_eq!(check(AtLeast, between("2", "3")), Met);
        assert_eq!(check(Equal, Enclosure::exact(d("2.0"))), Met);
        assert_eq!(check(Equal, between("1", "3")), Unclear);
        assert_eq!(
            check(Equal, Enclosure::exact(d("2.0000000000000000000001"))),
            Broken
        );
    }

    #[test]
    fn one_broken_condition_breaks_them_all() {
        let checked = |constraints: &[Constraint]| {
            assess_constraints(constraints, &[between("0", "4")], &mut budget())
        };
        let unclear = is(Relation::AtMost, "2");
        let broken = is(Relation::AtLeast, "5");
        assert_eq!(checked(&[unclear, broken]), Ok(Feasibility::Broken));
        assert_eq!(checked(&[]), Ok(Feasibility::Met));
    }
}
