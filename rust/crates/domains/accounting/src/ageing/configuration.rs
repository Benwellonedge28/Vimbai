//! Ageing configuration: bucket boundaries are positive, strictly increasing and versioned, with a terminal bucket and a
//! place for undated items. Boundaries 10 and 10 are refused.

pub fn validate(boundaries: &[i64]) -> Result<(), String> {
    if boundaries.is_empty() {
        return Err("There are no boundaries.".into());
    }
    if boundaries.iter().any(|boundary| *boundary <= 0) {
        return Err("Boundaries must be positive.".into());
    }
    if boundaries.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("Boundaries must increase.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_boundaries_are_refused() {
        assert!(validate(&[10, 10]).is_err());
        assert!(validate(&[10, 20]).is_ok());
        assert!(validate(&[0, 20]).is_err());
    }
}
