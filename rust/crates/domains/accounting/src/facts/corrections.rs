//! Corrections: a wrong fact is corrected by a new edition and a linked reversal or adjustment decision. The committed
//! original is never rewritten.

use super::business_fact::BusinessFact;

/// Make the next edition of a fact, linked to the one it corrects.
pub fn correct(original: &BusinessFact, changed: impl FnOnce(&mut BusinessFact)) -> BusinessFact {
    let mut next = original.clone();
    changed(&mut next);
    next.edition = original.edition + 1;
    next.corrects = Some((original.id.clone(), original.edition));
    next
}

#[cfg(test)]
mod tests {
    use super::super::business_fact::sample;
    use super::super::types::FactKind;
    use super::*;

    #[test]
    fn a_correction_is_a_new_linked_edition() {
        let original = sample(FactKind::Sale);
        let fixed = correct(&original, |fact| fact.quantities[0].amount = "30.00".into());
        assert_eq!(original.quantities[0].amount, "25.00");
        assert_eq!(fixed.edition, 2);
        assert_eq!(fixed.corrects, Some(("fact-1".into(), 1)));
    }
}
