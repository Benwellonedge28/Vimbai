//! Each ledger in a transfer commits to its own side: which participant, which entry and at which edition of the transfer. A side
//! committed for another edition is not part of this transfer.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideCommitment {
    pub participant: String,
    pub entry: String,
    pub transfer_edition: u32,
}

pub fn sides_agree(sides: &[SideCommitment], edition: u32) -> bool {
    !sides.is_empty() && sides.iter().all(|one| one.transfer_edition == edition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_from_an_older_edition_breaks_the_transfer() {
        let side = |who: &str, edition| SideCommitment {
            participant: who.into(),
            entry: "e".into(),
            transfer_edition: edition,
        };
        assert!(sides_agree(&[side("b1", 2), side("b2", 2)], 2));
        assert!(!sides_agree(&[side("b1", 2), side("b2", 1)], 2));
    }
}
