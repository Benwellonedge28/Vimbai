//! Effective time in the vocabulary: when a business fact took effect, held apart from when it was known, recognised and
//! posted.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instants {
    pub effective: String,
    pub known: String,
    pub recognised: Option<String>,
    pub posted: Option<String>,
}

pub fn instants(effective: &str, known: &str) -> Result<Instants, String> {
    if effective.is_empty() || known.is_empty() {
        return Err("Both the effective and known times are needed.".into());
    }
    Ok(Instants {
        effective: effective.into(),
        known: known.into(),
        recognised: None,
        posted: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_instant_is_its_own() {
        let times = instants("2027-02-28", "2027-03-05").unwrap();
        assert_eq!((times.recognised, times.posted), (None, None));
        assert!(instants("", "2027-03-05").is_err());
    }
}
