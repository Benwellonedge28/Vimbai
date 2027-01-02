//! Why a suggestion was made, in words a person can check: the word it matched and the rule that word triggers.

use crate::principles::suggestions::candidate::Suggested;

pub fn explain(suggested: &Suggested) -> String {
    format!(
        "The description mentions \"{}\", so the {} template fits: debit {}, credit {}. Check that this is what happened.",
        suggested.because, suggested.template, suggested.debit, suggested.credit
    )
}
