//! Revaluation measurement: a qualified valuation cut covering the declared class. Valuation dates are never mixed, and a
//! stale carrying amount is not used.

pub fn check(valuation_dates: &[&str], carrying_as_of: &str) -> Result<String, String> {
    let Some(first) = valuation_dates.first() else {
        return Err("There is no valuation.".into());
    };
    if valuation_dates.iter().any(|date| date != first) {
        return Err("The class was valued on different dates.".into());
    }
    if carrying_as_of != *first {
        return Err(format!(
            "The carrying amount is at {carrying_as_of}, not the valuation date {first}."
        ));
    }
    Ok((*first).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_not_mixed() {
        assert!(check(&["2027-01-31", "2027-01-31"], "2027-01-31").is_ok());
        assert!(check(&["2027-01-31", "2026-12-31"], "2027-01-31").is_err());
        assert!(check(&["2027-01-31"], "2026-12-31").is_err());
    }
}
