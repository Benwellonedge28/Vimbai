//! A request to a ledger service: what is asked, in which scope, by whom, at which cut, with which idempotency key and budget. The
//! idempotency key names the request and stays the same across attempts; a trace id is for diagnosis and names nothing.

use crate::foundation::ServiceScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceRequest {
    pub title: String,
    pub scope: ServiceScope,
    pub caller: String,
    /// The journal edition asked for; `None` asks for the latest and says which it got.
    pub cut: Option<u64>,
    pub idempotency: Option<String>,
    pub budget: Option<u64>,
}

/// What came of a request whose source could not be read: what was asked, kept, and an outcome that says it is unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unanswered {
    pub asked: ServiceRequest,
    pub outcome: &'static str,
}

impl ServiceRequest {
    pub fn new(title: &str, scope: ServiceScope, caller: &str, cut: Option<u64>) -> Self {
        Self {
            title: title.to_owned(),
            scope,
            caller: caller.to_owned(),
            cut,
            idempotency: None,
            budget: None,
        }
    }

    pub fn with_budget(mut self, most: u64) -> Self {
        self.budget = Some(most);
        self
    }

    pub fn with_key(mut self, key: &str) -> Self {
        self.idempotency = Some(key.to_owned());
        self
    }

    pub fn unanswered(self) -> Unanswered {
        Unanswered {
            asked: self,
            outcome: "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_whose_source_is_unavailable_keeps_what_it_asked() {
        let scope = ServiceScope::book("t", "b").unwrap();
        let asked = ServiceRequest::new("selection A", scope, "caller", Some(1)).with_key("K");
        let answer = asked.clone().unanswered();
        assert_eq!(answer.asked, asked);
        assert_eq!(answer.outcome, "unknown");
    }
}
