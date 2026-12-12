//! Only a directly applicable Book rule can satisfy the mandatory Book policy gate.

use super::RuleLayer;

pub(crate) fn supplies_book_policy(layer: RuleLayer) -> bool {
    matches!(layer, RuleLayer::Book)
}
