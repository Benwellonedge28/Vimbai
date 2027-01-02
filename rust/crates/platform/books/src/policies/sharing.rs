//! Whether a Book may be shared outside its members, under the sharing policy in effect. Without one, it is not.

use super::{Category, PolicyRecord};
use crate::contracts::Binding;

pub fn may_share(records: &[PolicyRecord], asked: &Binding, with_outsiders: bool) -> bool {
    !with_outsiders
        || records
            .iter()
            .any(|record| record.category == Category::Sharing && record.in_effect(asked))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::record;

    #[test]
    fn outsiders_need_a_policy_in_effect() {
        let applied = record(Category::Sharing, Stage::Applied, true);
        assert!(may_share(&[], &applied.binding, false));
        assert!(!may_share(&[], &applied.binding, true));
        assert!(may_share(
            std::slice::from_ref(&applied),
            &applied.binding,
            true
        ));
    }
}
