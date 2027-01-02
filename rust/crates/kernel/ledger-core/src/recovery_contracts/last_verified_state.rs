//! The last state a recovery can stand on is the latest cut that was verified complete, not the highest cut anyone saw. A later cut seen
//! only in part is reported beside it as incomplete.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub at: u64,
    pub complete: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LastVerified {
    pub verified: Option<u64>,
    pub later_incomplete: Vec<u64>,
}

pub fn last_verified(cuts: &[Cut]) -> LastVerified {
    let verified = cuts
        .iter()
        .filter(|one| one.complete)
        .map(|one| one.at)
        .max();
    LastVerified {
        verified,
        later_incomplete: cuts
            .iter()
            .filter(|one| !one.complete && Some(one.at) > verified)
            .map(|one| one.at)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_complete_cut_at_ten_stands_though_fourteen_was_seen_in_part() {
        let result = last_verified(&[
            Cut {
                at: 10,
                complete: true,
            },
            Cut {
                at: 14,
                complete: false,
            },
        ]);
        assert_eq!(
            result,
            LastVerified {
                verified: Some(10),
                later_incomplete: vec![14]
            }
        );
    }
}
