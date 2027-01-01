//! What a proof shows about completeness: a consistency proof shows the earlier tree is the start of the later one, and so nothing before
//! its size was taken out. It shows nothing about entries after the later root.

#[derive(Debug, PartialEq, Eq)]
pub struct Shown {
    pub nothing_removed_through: u64,
    pub says_nothing_after: u64,
}

pub fn shown_by_consistency(first_size: u64, second_size: u64, proof_holds: bool) -> Option<Shown> {
    proof_holds.then_some(Shown {
        nothing_removed_through: first_size,
        says_nothing_after: second_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_consistency_proof_covers_up_to_the_earlier_size_and_no_further() {
        assert_eq!(
            shown_by_consistency(4, 9, true),
            Some(Shown {
                nothing_removed_through: 4,
                says_nothing_after: 9
            })
        );
        assert_eq!(shown_by_consistency(4, 9, false), None);
    }
}
