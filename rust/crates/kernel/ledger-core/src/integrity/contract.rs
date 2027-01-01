//! What an integrity check may claim: a chain walk shows the entries given are linked and unchanged; a matched trusted checkpoint also
//! shows nothing was removed up to it; nothing shows the entries after the last checkpoint are all there.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim {
    LinkedAndUnchanged,
    CompleteUpTo(u64),
}

pub fn may_claim(walk_verified: bool, trusted_checkpoint_at: Option<u64>) -> Vec<Claim> {
    let mut out = Vec::new();
    if walk_verified {
        out.push(Claim::LinkedAndUnchanged);
        if let Some(at) = trusted_checkpoint_at {
            out.push(Claim::CompleteUpTo(at));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completeness_is_claimed_only_up_to_a_trusted_checkpoint_after_a_verified_walk() {
        assert_eq!(may_claim(true, None), vec![Claim::LinkedAndUnchanged]);
        assert_eq!(
            may_claim(true, Some(40)),
            vec![Claim::LinkedAndUnchanged, Claim::CompleteUpTo(40)]
        );
        assert!(may_claim(false, Some(40)).is_empty());
    }
}
