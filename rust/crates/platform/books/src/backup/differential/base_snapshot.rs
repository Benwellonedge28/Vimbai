//! The baseline a differential backup compares against: the snapshot chosen, by its id, not whichever is newest.

pub fn baseline<'a>(chosen: &'a str, _newest_incremental: &str) -> &'a str {
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_baseline_is_used() {
        assert_eq!(baseline("full-jan", "inc-mar-3"), "full-jan");
    }
}
