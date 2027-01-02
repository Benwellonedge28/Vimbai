//! An economic event: a change in resources or obligations that its owner observed. A quote, an order, a provider's
//! acknowledgement or an estimate is not one.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation {
    Observed,
    Quote,
    Order,
    ProviderAcknowledgement,
    Estimate,
}

pub fn parse(tag: &str) -> Option<Observation> {
    match tag {
        "observed" => Some(Observation::Observed),
        "quote" => Some(Observation::Quote),
        "order" => Some(Observation::Order),
        "provider_acknowledgement" => Some(Observation::ProviderAcknowledgement),
        "estimate" => Some(Observation::Estimate),
        _ => None,
    }
}

/// Accept an event only when its owner observed the change.
pub fn accept(observation: Observation, from_owner: bool) -> Result<(), String> {
    match (observation, from_owner) {
        (Observation::Observed, true) => Ok(()),
        (Observation::Observed, false) => {
            Err("Only the owner of this change can report that it happened.".into())
        }
        (other, _) => Err(format!("{other:?} is not a change that happened.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_owner_observation_is_an_event() {
        assert!(accept(Observation::Observed, true).is_ok());
        assert!(accept(Observation::Observed, false).is_err());
        assert!(accept(Observation::Quote, true).is_err());
        assert!(accept(parse("estimate").unwrap(), true).is_err());
        assert_eq!(parse("rumour"), None);
    }
}
