//! Rolling a blocked migration back: the reason it was blocked is recorded and the records that were already verified
//! stay exactly as they were.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocked {
    pub reason: String,
    pub kept: Vec<String>,
}

pub fn roll_back(reason: &str, verified_before: &[String]) -> Blocked {
    Blocked {
        reason: reason.to_owned(),
        kept: verified_before.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rollback_keeps_what_was_verified() {
        let blocked = roll_back("owners crossed", &["a".into()]);
        assert_eq!(blocked.kept, ["a"]);
        assert_eq!(blocked.reason, "owners crossed");
    }
}
