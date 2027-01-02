//! Who asked for an operation, as Security identified them: an opaque reference to the person or the one acting for them, and the
//! operation it was for. It carries no password, token or permission, and cannot be reused to act again.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorRef {
    pub actor: String,
    /// The person acting on the actor's behalf, if any.
    pub on_behalf: Option<String>,
    pub operation: String,
}

impl ActorRef {
    /// Whether this reference was given for this operation; a reference for another operation does not stand for this one.
    pub fn for_operation(&self, operation: &str) -> bool {
        self.operation == operation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_given_for_one_operation_does_not_stand_for_another() {
        let asked = ActorRef {
            actor: "u-1".into(),
            on_behalf: None,
            operation: "op-1".into(),
        };
        assert!(asked.for_operation("op-1"));
        assert!(!asked.for_operation("op-2"));
    }
}
