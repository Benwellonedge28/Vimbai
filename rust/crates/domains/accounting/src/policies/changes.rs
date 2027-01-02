//! Policy changes: the editions before and after, the reason and the approved activation are recorded. A decision already
//! made is never changed.

pub struct Change<'a> {
    pub before: u32,
    pub after: u32,
    pub reason: &'a str,
    pub activation: Option<&'a str>,
}

pub fn active(change: &Change) -> Result<u32, String> {
    if change.after <= change.before {
        return Err("A change moves to a later edition.".into());
    }
    change
        .activation
        .map(|_| change.after)
        .ok_or_else(|| "The change has no approved activation.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_needs_its_activation() {
        assert!(active(&Change {
            before: 1,
            after: 2,
            reason: "new standard",
            activation: None
        })
        .is_err());
        assert_eq!(
            active(&Change {
                before: 1,
                after: 2,
                reason: "new standard",
                activation: Some("board-7")
            })
            .unwrap(),
            2
        );
    }
}
