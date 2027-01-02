//! Whether a Book may be exported or moved, under the portability policy in effect. With no such policy in effect the
//! answer is no, said as such, not a default yes.

use super::{Category, PolicyRecord};
use crate::contracts::Binding;

pub fn may_export(records: &[PolicyRecord], asked: &Binding) -> bool {
    records
        .iter()
        .any(|record| record.category == Category::Portability && record.in_effect(asked))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::record;

    #[test]
    fn no_policy_means_no_export() {
        let applied = record(Category::Portability, Stage::Applied, true);
        assert!(!may_export(&[], &applied.binding));
        assert!(may_export(std::slice::from_ref(&applied), &applied.binding));
        assert!(!may_export(
            &[record(Category::Portability, Stage::Applied, false)],
            &applied.binding
        ));
    }
}
