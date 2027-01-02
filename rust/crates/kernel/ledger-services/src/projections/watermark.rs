//! The highest position applied with nothing missing before it. A later position seen across a gap does not move it.

pub fn watermark(applied: &[u64]) -> u64 {
    let mut sorted = applied.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut reached = 0;
    for position in sorted {
        if position == reached + 1 {
            reached = position;
        } else if position > reached + 1 {
            break;
        }
    }
    reached
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_holds_the_watermark_back() {
        assert_eq!(watermark(&[1, 2, 3, 5, 6]), 3);
        assert_eq!(watermark(&[2, 3]), 0);
        assert_eq!(watermark(&[3, 1, 2]), 3);
    }
}
