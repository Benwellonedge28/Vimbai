//! The privacy policy a Book follows. A record restored from history shows what the policy was then; it is not the
//! policy now, and it is kept read-only until the owner confirms the current one.

use super::PolicyRecord;
use crate::contracts::Binding;

/// Which privacy record governs today: the current one, never a restored historical one.
pub fn governing<'a>(
    current: Option<&'a PolicyRecord>,
    _restored: Option<&'a PolicyRecord>,
    asked: &Binding,
) -> Option<&'a PolicyRecord> {
    current.filter(|record| record.in_effect(asked))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::{record, Category};

    #[test]
    fn a_restored_privacy_policy_does_not_govern() {
        let restored = record(Category::Privacy, Stage::Applied, true);
        assert!(governing(None, Some(&restored), &restored.binding).is_none());
        assert!(governing(Some(&restored), None, &restored.binding).is_some());
    }
}
