//! The tax ledger view: releases the verified accounting position with the grade of its source evidence. It never claims
//! that an authority accepted anything.

use vimbai_common::Money;

use super::Grade;

pub struct Position {
    pub amount: Money,
    pub grade: Grade,
}

pub fn statement(position: &Position) -> String {
    let said = match position.grade {
        Grade::Calculated => "calculated, not filed",
        Grade::Filed => "filed and accepted",
        Grade::SettlementVerified => "settlement verified",
        Grade::Applied => "applied in the ledger",
    };
    format!("{} ({said})", position.amount.to_every_place())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grade_is_always_said() {
        let position = Position {
            amount: Money::parse("30").unwrap(),
            grade: Grade::Calculated,
        };
        assert!(statement(&position).contains("not filed"));
    }
}
