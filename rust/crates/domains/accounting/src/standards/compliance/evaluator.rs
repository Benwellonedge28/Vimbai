//! The evaluator: each requirement is checked against typed evidence, the same way every time, and answers Satisfied,
//! Finding, NotApplicable or NotEvaluated. It gives no legal attestation and writes nothing to the ledger.

use super::evidence::{accept, Evidence};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Result {
    Satisfied,
    Finding(String),
    NotApplicable,
    NotEvaluated(String),
}

pub fn evaluate(
    requirement: &str,
    edition: &str,
    book: &str,
    applicable: bool,
    held: &[Evidence],
    meets_criteria: impl Fn(&Evidence) -> bool,
) -> Result {
    if !applicable {
        return Result::NotApplicable;
    }
    let mut reasons = Vec::new();
    for evidence in held
        .iter()
        .filter(|evidence| evidence.requirement == requirement)
    {
        match accept(evidence, requirement, edition, book, |_| true) {
            Ok(()) if meets_criteria(evidence) => return Result::Satisfied,
            Ok(()) => {
                return Result::Finding(format!(
                    "{requirement}: the evidence does not meet the criteria."
                ))
            }
            Err(reason) => reasons.push(reason),
        }
    }
    Result::NotEvaluated(if reasons.is_empty() {
        format!("{requirement} has no evidence.")
    } else {
        reasons.join(" ")
    })
}

#[cfg(test)]
mod tests {
    use super::super::evidence::evidence;
    use super::*;

    #[test]
    fn each_requirement_gets_one_typed_result() {
        let held = vec![evidence("r1", "book-b"), evidence("r2", "book-c")];
        assert_eq!(
            evaluate("r1", "2026", "book-b", true, &held, |_| true),
            Result::Satisfied
        );
        assert!(matches!(
            evaluate("r1", "2026", "book-b", true, &held, |_| false),
            Result::Finding(_)
        ));
        assert!(matches!(
            evaluate("r2", "2026", "book-b", true, &held, |_| true),
            Result::NotEvaluated(_)
        ));
        assert_eq!(
            evaluate("r3", "2026", "book-b", false, &held, |_| true),
            Result::NotApplicable
        );
    }
}
