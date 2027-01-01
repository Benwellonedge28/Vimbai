//! A restored snapshot is checked by reading it back where it was restored and comparing the cut it holds with the cut intended. The same
//! row count at another cut is a mismatch, reported with both cuts.

#[derive(Debug, PartialEq, Eq)]
pub enum SnapshotCheck {
    AtIntendedCut,
    OtherCut { intended: u64, observed: u64 },
    NotReadBack,
}

pub fn check_snapshot(intended: u64, observed: Option<u64>) -> SnapshotCheck {
    match observed {
        None => SnapshotCheck::NotReadBack,
        Some(cut) if cut == intended => SnapshotCheck::AtIntendedCut,
        Some(cut) => SnapshotCheck::OtherCut {
            intended,
            observed: cut,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_from_the_cut_before_is_a_mismatch() {
        assert_eq!(
            check_snapshot(3, Some(2)),
            SnapshotCheck::OtherCut {
                intended: 3,
                observed: 2
            }
        );
        assert_eq!(check_snapshot(3, Some(3)), SnapshotCheck::AtIntendedCut);
        assert_eq!(check_snapshot(3, None), SnapshotCheck::NotReadBack);
    }
}
