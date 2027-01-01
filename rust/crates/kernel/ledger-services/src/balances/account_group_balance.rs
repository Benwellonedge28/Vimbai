//! A group's balance: every account under it in the chart's tree at the view's edition, added on the group's side. An account the
//! caller may not see is left out and the group says it is partial.

use vimbai_common::Money;

use crate::account_reference::hierarchy_reference::Hierarchy;
use crate::foundation::completeness::Completeness;

pub fn group(
    tree: &Hierarchy,
    top: &str,
    balance: impl Fn(&str) -> Option<Money>,
    sees: impl Fn(&str) -> bool,
) -> (Money, Completeness) {
    let mut total = Money::zero();
    let mut coverage = Completeness::Complete;
    for account in std::iter::once(top.to_owned()).chain(tree.below(top)) {
        if !sees(&account) {
            coverage = Completeness::Partial;
            continue;
        }
        if let Some(amount) = balance(&account) {
            total = total.plus(&amount);
        }
    }
    (total, coverage)
}
