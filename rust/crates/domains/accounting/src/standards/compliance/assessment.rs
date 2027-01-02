//! An assessment combines the row results under one revision and population. One mandatory requirement left unchecked
//! stops the assessment passing, whatever an older interface reported.

use super::evaluator::Result;

#[derive(Debug, PartialEq, Eq)]
pub enum Overall {
    Pass,
    Fail,
    Incomplete,
}

pub struct Assessment {
    pub revision: u32,
    pub rows: Vec<(String, bool, Result)>,
}

impl Assessment {
    pub fn overall(&self) -> Overall {
        if self
            .rows
            .iter()
            .any(|(_, _, result)| matches!(result, Result::Finding(_)))
        {
            return Overall::Fail;
        }
        if self
            .rows
            .iter()
            .any(|(_, mandatory, result)| *mandatory && matches!(result, Result::NotEvaluated(_)))
        {
            return Overall::Incomplete;
        }
        Overall::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::super::evaluator::evaluate;
    use super::super::evidence::evidence;
    use super::*;

    #[test]
    fn one_unchecked_mandatory_requirement_leaves_it_incomplete() {
        let held = vec![evidence("r1", "book-b"), evidence("r2", "book-c")];
        let rows = ["r1", "r2"]
            .iter()
            .map(|id| {
                (
                    (*id).to_string(),
                    true,
                    evaluate(id, "2026", "book-b", true, &held, |_| true),
                )
            })
            .collect();
        let assessment = Assessment { revision: 1, rows };
        assert_eq!(assessment.rows[0].2, Result::Satisfied);
        assert!(matches!(assessment.rows[1].2, Result::NotEvaluated(_)));
        assert_eq!(assessment.overall(), Overall::Incomplete);
    }
}
