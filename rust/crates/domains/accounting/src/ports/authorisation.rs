//! The authorisation port: the current decision for an action, scope and version. No grant is created here, and a missing
//! decision is never read as unrestricted access.

use super::Reply;

pub trait Authorisation {
    fn decide(&self, actor: &str, action: &str, scope: &str, version: u32) -> Reply<bool>;
}

pub fn allowed(
    port: &impl Authorisation,
    actor: &str,
    action: &str,
    scope: &str,
    version: u32,
) -> bool {
    matches!(
        port.decide(actor, action, scope, version),
        Reply::Done(true)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Silent;

    impl Authorisation for Silent {
        fn decide(&self, _: &str, _: &str, _: &str, _: u32) -> Reply<bool> {
            Reply::Unavailable {
                reference: "authz-down".into(),
            }
        }
    }

    #[test]
    fn no_answer_is_not_permission() {
        assert!(!allowed(&Silent, "u-1", "post", "book-b", 1));
    }
}
