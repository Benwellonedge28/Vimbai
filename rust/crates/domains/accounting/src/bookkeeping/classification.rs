//! Classifying a source fact: by the economic event and the approved coding. The immutable origin stays as it came, and a
//! label's text is never taken as the fact's identity.

pub struct Classified<'a> {
    pub origin: &'a str,
    pub event: &'a str,
    pub coding: &'a str,
}

pub fn classify<'a>(
    origin: &'a str,
    recognised_event: Option<&'a str>,
    approved_coding: Option<&'a str>,
    _label: &str,
) -> Result<Classified<'a>, String> {
    Ok(Classified {
        origin,
        event: recognised_event.ok_or("The economic event is not recognised.")?,
        coding: approved_coding.ok_or("There is no approved coding.")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_does_not_classify() {
        assert!(classify("src-1", None, Some("sales"), "Sale").is_err());
        assert_eq!(
            classify("src-1", Some("sale"), Some("sales"), "Refund")
                .unwrap()
                .event,
            "sale"
        );
    }
}
