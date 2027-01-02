//! The places missing from a history between its first and last, by their own numbers. Missing places are listed, never closed up.

use crate::integrity::hash_chains::Committed;

pub fn missing_places(committed: &[Committed]) -> Vec<u64> {
    let held: std::collections::BTreeSet<u64> = committed.iter().map(|one| one.sequence).collect();
    let (Some(first), Some(last)) = (held.first().copied(), held.last().copied()) else {
        return Vec::new();
    };
    (first..=last).filter(|at| !held.contains(at)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::digest::Digest;

    #[test]
    fn places_ten_and_twelve_leave_eleven_missing() {
        let digest = Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [0; 32],
        };
        let at = |sequence| Committed {
            sequence,
            predecessor: digest,
            digest,
        };
        assert_eq!(missing_places(&[at(10), at(12)]), vec![11]);
        assert!(missing_places(&[]).is_empty());
    }
}
