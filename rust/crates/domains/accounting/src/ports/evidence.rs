//! The evidence port: independently issued evidence read by exact version and scope. What the issuer will not disclose
//! stays unknown.

use super::Reply;

pub trait Evidence {
    fn read(&self, reference: &str, version: u32, scope: &str) -> Reply<String>;
}

pub fn known(port: &impl Evidence, reference: &str, version: u32, scope: &str) -> Option<String> {
    match port.read(reference, version, scope) {
        Reply::Done(evidence) => Some(evidence),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Withheld;

    impl Evidence for Withheld {
        fn read(&self, reference: &str, _: u32, _: &str) -> Reply<String> {
            Reply::Unavailable {
                reference: reference.into(),
            }
        }
    }

    #[test]
    fn undisclosed_evidence_is_unknown() {
        assert_eq!(known(&Withheld, "R", 1, "book-b"), None);
    }
}
