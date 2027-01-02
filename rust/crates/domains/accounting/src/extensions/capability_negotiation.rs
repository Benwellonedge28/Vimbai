//! Capability negotiation with a provider: it is asked only after it states a supported contract version and every
//! capability flag the request needs. A missing capability is a refusal, never a quiet fall back to a weaker meaning.

pub fn admit(
    supported_versions: &[u32],
    flags: &[&str],
    wanted_version: u32,
    needed: &[&str],
) -> Result<(), String> {
    if !supported_versions.contains(&wanted_version) {
        return Err(format!(
            "The provider does not speak contract version {wanted_version}."
        ));
    }
    let missing: Vec<&str> = needed
        .iter()
        .filter(|flag| !flags.contains(flag))
        .copied()
        .collect();
    if !missing.is_empty() {
        return Err(format!("The provider lacks {}.", missing.join(", ")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_flag_refuses_rather_than_downgrades() {
        assert!(admit(&[1, 2], &["fair_value", "disclosure"], 2, &["fair_value"]).is_ok());
        assert!(admit(&[1], &["fair_value"], 2, &["fair_value"]).is_err());
        assert!(admit(&[2], &["cost"], 2, &["fair_value"]).is_err());
    }
}
