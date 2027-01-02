//! Reading an old snapshot. It is read with the type edition it was taken under, even if the Book has changed type
//! since; an earlier edition is never reinterpreted as the current one.

use super::descriptor::SnapshotDescriptor;
use crate::foundation::book_type::Classification;

pub fn read_as(snapshot: &SnapshotDescriptor, _current: &Classification) -> Classification {
    snapshot.classification.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;
    use crate::snapshots::descriptor::sample;

    #[test]
    fn an_old_snapshot_keeps_its_own_type() {
        let now = Classification::Resolved {
            profile: BookTypeId::SoleTrader,
            edition: 2,
        };
        assert_eq!(
            read_as(&sample(), &now),
            Classification::Resolved {
                profile: BookTypeId::Hustle,
                edition: 1
            }
        );
    }
}
