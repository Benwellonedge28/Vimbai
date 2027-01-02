//! Applying a policy prospectively: only from its effective date. Earlier decisions and ledger records are untouched.

pub fn edition_for(on: &str, effective_from: &str, old: u32, new: u32) -> u32 {
    if on >= effective_from {
        new
    } else {
        old
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earlier_dates_keep_the_old_edition() {
        assert_eq!(edition_for("2026-12-31", "2027-01-01", 1, 2), 1);
        assert_eq!(edition_for("2027-01-01", "2027-01-01", 1, 2), 2);
    }
}
