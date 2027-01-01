//! Which checks each kind of effect must pass, by name, so a kind cannot quietly skip one. A reversal passes every check an entry does,
//! and the mirror check besides.

use crate::invariants::invariant_id::InvariantId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Entry,
    Reversal,
}

/// The invariants an effect of this kind is checked against, by number.
pub fn required(kind: EffectKind) -> Vec<InvariantId> {
    let entry = [1, 3, 5, 6, 7, 10, 22];
    let numbers: Vec<u8> = match kind {
        EffectKind::Entry => entry.to_vec(),
        EffectKind::Reversal => entry.iter().copied().chain([13, 14, 15, 16]).collect(),
    };
    numbers
        .into_iter()
        .filter_map(|one| InvariantId::new(one).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reversal_is_held_to_every_check_an_entry_is_and_more() {
        let entry = required(EffectKind::Entry);
        let reversal = required(EffectKind::Reversal);
        assert!(entry.iter().all(|one| reversal.contains(one)));
        assert!(reversal.contains(&InvariantId::new(14).unwrap()));
        assert!(!entry.contains(&InvariantId::new(14).unwrap()));
    }
}
