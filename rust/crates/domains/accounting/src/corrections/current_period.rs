//! Correcting in the current period: the governed treatment for the current window, with the original period and
//! effective facts kept.

pub struct Placed<'a> {
    pub posted_in: &'a str,
    pub original_period: &'a str,
}

pub fn place<'a>(current: &'a str, original_period: &'a str) -> Placed<'a> {
    Placed {
        posted_in: current,
        original_period,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_original_period_is_remembered() {
        let placed = place("2027-03", "2027-01");
        assert_eq!(
            (placed.posted_in, placed.original_period),
            ("2027-03", "2027-01")
        );
    }
}
