//! Positions are numbered within a stream and an epoch. Gaps are reported by their actual numbers.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub stream: String,
    pub epoch: u32,
    pub at: u64,
}

pub fn gaps(positions: &[Position]) -> Vec<Position> {
    let mut sorted = positions.to_vec();
    sorted.sort();
    let mut out = Vec::new();
    for pair in sorted.windows(2) {
        if pair[0].stream == pair[1].stream && pair[0].epoch == pair[1].epoch {
            out.extend((pair[0].at + 1..pair[1].at).map(|at| Position {
                at,
                ..pair[0].clone()
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_ten_and_twelve_report_eleven_missing_in_that_stream() {
        let at = |stream: &str, at| Position {
            stream: stream.into(),
            epoch: 1,
            at,
        };
        assert_eq!(gaps(&[at("L", 10), at("L", 12)]), vec![at("L", 11)]);
        assert!(gaps(&[at("L", 10), at("M", 12)]).is_empty());
    }
}
