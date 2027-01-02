//! Unresolved items: missing mappings, unknown amounts and evidence still unresolved are shown as what they are, never
//! collapsed into zero.

#[derive(Debug, PartialEq, Eq)]
pub enum Unresolved {
    MissingMapping(String),
    UnknownAmount(String),
    UnresolvedEvidence(String),
}

pub fn count(items: &[Unresolved]) -> (usize, usize, usize) {
    items
        .iter()
        .fold((0, 0, 0), |(mapping, amount, evidence), item| match item {
            Unresolved::MissingMapping(_) => (mapping + 1, amount, evidence),
            Unresolved::UnknownAmount(_) => (mapping, amount + 1, evidence),
            Unresolved::UnresolvedEvidence(_) => (mapping, amount, evidence + 1),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_is_counted() {
        assert_eq!(
            count(&[
                Unresolved::MissingMapping("L3".into()),
                Unresolved::UnknownAmount("stock".into())
            ]),
            (1, 1, 0)
        );
    }
}
