//! Accounting's side of reporting: it interprets the ledger for a report and freezes the inputs. Rendering, publishing
//! and delivering a report belong to others. Every figure here says whether it is qualified, incomplete (with what is
//! missing) or unknown, and a report generated is not a report published.

pub mod comparatives;
pub mod completeness;
pub mod disclosures;
pub mod drill_down;
pub mod presentation_currency;
pub mod provenance;
pub mod request;
pub mod scope;
pub mod snapshot;
pub mod statements;
pub mod trial_balance;
pub mod validation;

use vimbai_common::Money;

/// The cut every figure in one report is read at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub book: String,
    pub cutoff: String,
    pub basis: String,
    pub currency: String,
    pub policy_edition: String,
}

impl Cut {
    pub fn new(book: &str, cutoff: &str) -> Cut {
        Cut {
            book: book.into(),
            cutoff: cutoff.into(),
            basis: "accrual".into(),
            currency: "USD".into(),
            policy_edition: "p1".into(),
        }
    }

    pub fn compatible(&self, other: &Cut) -> Result<(), String> {
        if self == other {
            Ok(())
        } else {
            Err(format!("The cuts differ: {self:?} and {other:?}."))
        }
    }
}

/// A figure and how far it can be relied on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Figure {
    Qualified(Money),
    Incomplete { known: Money, missing: Vec<String> },
    Unknown(String),
}

impl Figure {
    pub fn money(text: &str) -> Figure {
        Figure::Qualified(Money::parse(text).expect("an exact amount"))
    }

    pub fn qualified(&self) -> Option<&Money> {
        match self {
            Figure::Qualified(amount) => Some(amount),
            _ => None,
        }
    }

    /// Add two figures; anything unknown or incomplete makes the sum incomplete and names why.
    pub fn plus(&self, other: &Figure) -> Figure {
        self.combine(other, false)
    }

    pub fn minus(&self, other: &Figure) -> Figure {
        self.combine(other, true)
    }

    fn combine(&self, other: &Figure, subtract: bool) -> Figure {
        let parts = |figure: &Figure| match figure {
            Figure::Qualified(amount) => (amount.clone(), Vec::new()),
            Figure::Incomplete { known, missing } => (known.clone(), missing.clone()),
            Figure::Unknown(reason) => (Money::zero(), vec![reason.clone()]),
        };
        let (a, mut missing) = parts(self);
        let (b, more) = parts(other);
        missing.extend(more);
        let known = if subtract { a.minus(&b) } else { a.plus(&b) };
        if missing.is_empty() {
            Figure::Qualified(known)
        } else {
            Figure::Incomplete { known, missing }
        }
    }
}

/// A line of a statement, with the effects it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    pub figure: Figure,
    pub sources: Vec<String>,
}

pub fn sum(figures: &[Figure]) -> Figure {
    figures
        .iter()
        .fold(Figure::Qualified(Money::zero()), |total, figure| {
            total.plus(figure)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_part_makes_the_total_incomplete() {
        let profit = Figure::money("85")
            .minus(&Figure::money("10"))
            .minus(&Figure::Unknown("stock cost".into()));
        assert_eq!(
            profit,
            Figure::Incomplete {
                known: Money::parse("75").unwrap(),
                missing: vec!["stock cost".into()]
            }
        );
        assert_eq!(profit.qualified(), None);
        assert_eq!(
            sum(&[Figure::money("50"), Figure::money("35")]),
            Figure::money("85")
        );
    }
}
