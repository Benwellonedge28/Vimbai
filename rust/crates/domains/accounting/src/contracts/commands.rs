//! The commands contract: a command is acknowledged when it is accepted for processing. The acknowledgement says nothing
//! about whether anything was posted.

#[derive(Debug, PartialEq, Eq)]
pub enum Acknowledged {
    Accepted { command: String },
    Refused(super::Refusal),
}

pub fn acknowledge(command: &str, well_formed: bool, allowed: bool) -> Acknowledged {
    match (well_formed, allowed) {
        (true, true) => Acknowledged::Accepted {
            command: command.into(),
        },
        (_, false) => Acknowledged::Refused(super::Refusal::Denied("not allowed".into())),
        (false, true) => Acknowledged::Refused(super::Refusal::Denied("malformed".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_is_all_an_acknowledgement_says() {
        assert_eq!(
            acknowledge("cmd-1", true, true),
            Acknowledged::Accepted {
                command: "cmd-1".into()
            }
        );
        assert!(matches!(
            acknowledge("cmd-1", true, false),
            Acknowledged::Refused(_)
        ));
    }
}
