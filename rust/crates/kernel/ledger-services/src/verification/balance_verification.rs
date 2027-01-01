//! A balance verified at one cut: opening plus movements is the closing, exactly. A tolerance, when one is used, is said.

use vimbai_common::Money;

use crate::verification::result::Outcome;

pub fn verify(opening: &Money, movements: &Money, closing: &Money) -> Outcome {
    let worked = opening.plus(movements);
    if worked == *closing {
        Outcome::Pass
    } else {
        Outcome::Fail(format!(
            "opening and movements come to {} and the closing is {}",
            worked.to_every_place(),
            closing.to_every_place()
        ))
    }
}
