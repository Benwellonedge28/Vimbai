//! Validating the opening: debits and credits are conserved exactly and related ids are correct. Passing validation does
//! not mean anything was stored.

use vimbai_common::Money;

pub fn validate(lines: &[(Money, Money)], related_ids_ok: bool) -> Result<(), String> {
    let (debits, credits) = lines.iter().fold(
        (Money::zero(), Money::zero()),
        |(debits, credits), (debit, credit)| (debits.plus(debit), credits.plus(credit)),
    );
    if debits != credits {
        return Err(format!(
            "Debits {} and credits {} differ.",
            debits.to_every_place(),
            credits.to_every_place()
        ));
    }
    if !related_ids_ok {
        return Err("A related id is wrong.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debits_equal_credits() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(validate(
            &[(money("500"), Money::zero()), (Money::zero(), money("500"))],
            true
        )
        .is_ok());
        assert!(validate(
            &[(money("500"), Money::zero()), (Money::zero(), money("499"))],
            true
        )
        .is_err());
        assert!(validate(&[(money("500"), money("500"))], false).is_err());
    }
}
