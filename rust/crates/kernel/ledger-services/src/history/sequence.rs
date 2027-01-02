//! Positions as the source gave them. A gap stays visible; positions are never renumbered to hide it.

pub fn gaps(positions: &[u64]) -> Vec<(u64, u64)> {
    let mut sorted = positions.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
        .windows(2)
        .filter(|pair| pair[1] > pair[0] + 1)
        .map(|pair| (pair[0] + 1, pair[1] - 1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_is_reported_as_the_positions_missing() {
        assert_eq!(gaps(&[1, 2, 5, 6, 9]), vec![(3, 4), (7, 8)]);
        assert!(gaps(&[3, 1, 2]).is_empty());
    }
}
