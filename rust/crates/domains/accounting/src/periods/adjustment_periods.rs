//! Adjustment periods: an adjustment candidate needs an approved purpose, an effective date and the original period it
//! adjusts before it is scheduled.

pub fn schedule(
    purpose: Option<&str>,
    effective_on: Option<&str>,
    original_period: Option<&str>,
) -> Result<String, String> {
    match (purpose, effective_on, original_period) {
        (Some(purpose), Some(on), Some(period)) => {
            Ok(format!("{purpose} for {period} effective {on}"))
        }
        _ => Err("An adjustment needs its purpose, date and original period.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_required() {
        assert!(schedule(Some("audit"), Some("2027-01-31"), Some("2026-P12")).is_ok());
        assert!(schedule(Some("audit"), None, Some("2026-P12")).is_err());
    }
}
