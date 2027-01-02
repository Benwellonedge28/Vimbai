//! Streaming work through a budget: each piece is taken from the budget as it passes, so a long stream stops at the
//! limit with what it had done, rather than running a device out of room.

use super::Budget;
use crate::errors::BookError;

pub fn pass(budget: &mut Budget, pieces: &[&[u8]]) -> Result<usize, BookError> {
    let mut passed = 0;
    for piece in pieces {
        budget.take(piece.len() as u64, "streaming")?;
        passed += piece.len();
    }
    Ok(passed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_stops_at_its_budget() {
        let mut budget = Budget::new(5);
        assert!(pass(&mut budget, &[b"abc", b"def"]).is_err());
        assert_eq!(budget.used, 3);
    }
}
