//! Indirect tax adjustments: a correction links to the exact original tax treatment, the period it may be made in, and the
//! authority's own state.

pub fn adjust(
    original_treatment: Option<&str>,
    period_open_for_adjustment: bool,
    authority_state: &str,
) -> Result<String, String> {
    let original = original_treatment.ok_or("The correction must name the original treatment.")?;
    if !period_open_for_adjustment {
        return Err("That period no longer accepts adjustments.".into());
    }
    Ok(format!("adjusts {original} (authority: {authority_state})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_names_its_original() {
        assert!(adjust(Some("t-1"), true, "filed").is_ok());
        assert!(adjust(None, true, "filed").is_err());
        assert!(adjust(Some("t-1"), false, "filed").is_err());
    }
}
