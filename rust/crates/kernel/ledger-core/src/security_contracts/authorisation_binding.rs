//! An authorisation is for one actor, one Book, one kind of effect, one policy edition and one operation. It is checked against all five;
//! a match on four is not a match.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authorisation {
    pub actor: String,
    pub book: String,
    pub effect: String,
    pub policy_edition: u32,
    pub operation: String,
    pub decision: String,
}

pub fn authorises(
    granted: &Authorisation,
    actor: &str,
    book: &str,
    effect: &str,
    policy_edition: u32,
    operation: &str,
) -> bool {
    granted.actor == actor
        && granted.book == book
        && granted.effect == effect
        && granted.policy_edition == policy_edition
        && granted.operation == operation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_authorisation_for_another_operation_does_not_authorise_this_one() {
        let yes = Authorisation {
            actor: "u1".into(),
            book: "b".into(),
            effect: "post".into(),
            policy_edition: 2,
            operation: "op-1".into(),
            decision: "d-9".into(),
        };
        assert!(authorises(&yes, "u1", "b", "post", 2, "op-1"));
        assert!(!authorises(&yes, "u1", "b", "post", 2, "op-2"));
        assert!(!authorises(&yes, "u1", "b", "post", 3, "op-1"));
    }
}
