//! How long a Book's records are kept, under the retention policy in effect. A record is never due for removal while
//! no retention policy applies to it.

use super::{Category, PolicyRecord};
use crate::contracts::Binding;

/// Whether a record kept since `kept_since_year` may be removed in `year` under a policy of `years`.
pub fn due_for_removal(
    records: &[PolicyRecord],
    asked: &Binding,
    years: Option<i32>,
    kept_since_year: i32,
    year: i32,
) -> bool {
    let in_effect = records
        .iter()
        .any(|record| record.category == Category::Retention && record.in_effect(asked));
    matches!(years, Some(years) if in_effect && year - kept_since_year >= years)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::record;

    #[test]
    fn nothing_is_due_without_a_policy_in_effect() {
        let applied = record(Category::Retention, Stage::Applied, true);
        assert!(!due_for_removal(&[], &applied.binding, Some(7), 2010, 2027));
        assert!(due_for_removal(
            std::slice::from_ref(&applied),
            &applied.binding,
            Some(7),
            2010,
            2027
        ));
        assert!(!due_for_removal(
            std::slice::from_ref(&applied),
            &applied.binding,
            Some(7),
            2024,
            2027
        ));
    }
}
