//! How an account is classified: the kind (one of the five), the finer type a scheme gives it, the scheme's edition, and the label
//! it was shown with. The label can change; the classification is what is compared.

use crate::principles::account_types::category_of;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
    pub kind: String,
    pub scheme_type: String,
    pub scheme_edition: u32,
    pub label: String,
}

impl Classification {
    pub fn of(account_type: &str, scheme_edition: u32, label: &str) -> Self {
        Self {
            kind: category_of(account_type).unwrap_or("unknown").to_owned(),
            scheme_type: account_type.to_owned(),
            scheme_edition,
            label: label.to_owned(),
        }
    }

    /// Two classifications are the same when kind, type and edition agree, whatever they were labelled.
    pub fn same(&self, other: &Classification) -> bool {
        self.kind == other.kind
            && self.scheme_type == other.scheme_type
            && self.scheme_edition == other.scheme_edition
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relabelled_classification_is_the_same_one() {
        let one = Classification::of("current_asset", 1, "Current assets");
        let two = Classification::of("current_asset", 1, "Short-term assets");
        assert!(one.same(&two));
        assert_eq!(one.kind, "asset");
        assert_eq!(Classification::of("mystery", 1, "?").kind, "unknown");
    }
}
