//! Changes in share capital: the exact old and new facts and the authorised effect are traced. Earlier ownership is never
//! reassigned, and a description of 100 shares with no observed register change stays a description.

pub struct Change<'a> {
    pub old: &'a str,
    pub new: &'a str,
    pub authorised_effect: Option<&'a str>,
    pub register_observed: bool,
}

pub fn effective(change: &Change) -> bool {
    change.authorised_effect.is_some() && change.register_observed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_is_not_a_change() {
        assert!(!effective(&Change {
            old: "1,000 shares",
            new: "1,100 shares",
            authorised_effect: Some("resolution 3"),
            register_observed: false
        }));
    }
}
