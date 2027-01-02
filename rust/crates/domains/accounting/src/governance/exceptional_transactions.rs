//! Exceptional transactions: a case outside policy goes to scoped, authorised review. The ledger's own rules still apply;
//! review never gets round them.

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Normal,
    Review { reviewer_scope: String },
    Refused(String),
}

pub fn route(within_policy: bool, breaks_ledger_rule: bool, reviewer_scope: &str) -> Route {
    match (breaks_ledger_rule, within_policy) {
        (true, _) => Route::Refused("The ledger's rules cannot be set aside.".into()),
        (false, true) => Route::Normal,
        (false, false) => Route::Review {
            reviewer_scope: reviewer_scope.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_never_overrides_the_ledger() {
        assert!(matches!(
            route(false, true, "controller"),
            Route::Refused(_)
        ));
        assert_eq!(
            route(false, false, "controller"),
            Route::Review {
                reviewer_scope: "controller".into()
            }
        );
    }
}
