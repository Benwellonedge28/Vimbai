//! A role given to an account for a time: which role, under which chart revision, from and until when. An assignment that has ended
//! by the day a posting counts on answers nothing on that day.

use vimbai_common::dates::{on_or_after, on_or_before};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleAssignment {
    pub role: String,
    pub account: String,
    pub chart_revision: u64,
    pub valid_from: Option<String>,
    pub valid_until: Option<String>,
}

impl RoleAssignment {
    /// The role an account record carries, valid over the days it gives.
    pub fn of(account: &serde_json::Value, chart_revision: u64) -> Option<Self> {
        let text = |key: &str| {
            account
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        let role = text("role").to_lowercase();
        if role.is_empty() {
            return None;
        }
        let day = |key: &str| Some(text(key)).filter(|day| !day.is_empty());
        Some(Self {
            role,
            account: text("account_number"),
            chart_revision,
            valid_from: day("role_from"),
            valid_until: day("role_until"),
        })
    }

    pub fn holds_on(&self, day: Option<&str>) -> bool {
        let Some(day) = day else { return true };
        self.valid_from
            .as_deref()
            .is_none_or(|first| on_or_after(day, first))
            && self
                .valid_until
                .as_deref()
                .is_none_or(|last| on_or_before(day, last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_assignment_that_ended_answers_nothing_after_it() {
        let role = RoleAssignment::of(
            &json!({"account_number": "4000", "role": "Sales", "role_until": "2026-06-30"}),
            2,
        )
        .expect("a role");
        assert_eq!(role.role, "sales");
        assert!(role.holds_on(Some("2026-06-30")));
        assert!(!role.holds_on(Some("2026-07-01")));
        assert!(RoleAssignment::of(&json!({"account_number": "6100"}), 2).is_none());
    }
}
