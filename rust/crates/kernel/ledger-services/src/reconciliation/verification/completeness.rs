//! The examined ranges cover the days asked without gaps or overlaps.

pub fn covers(mut ranges: Vec<(String, String)>, from: &str, until: &str) -> bool {
    ranges.sort();
    let mut reached = from.to_owned();
    for (start, end) in ranges {
        if start != reached {
            return false;
        }
        reached = end;
    }
    reached == until
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_or_an_overlap_is_not_coverage() {
        let range = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert!(covers(
            vec![
                range("2026-03-16", "2026-04-01"),
                range("2026-03-01", "2026-03-16")
            ],
            "2026-03-01",
            "2026-04-01"
        ));
        assert!(!covers(
            vec![
                range("2026-03-01", "2026-03-10"),
                range("2026-03-16", "2026-04-01")
            ],
            "2026-03-01",
            "2026-04-01"
        ));
        assert!(!covers(
            vec![
                range("2026-03-01", "2026-03-20"),
                range("2026-03-16", "2026-04-01")
            ],
            "2026-03-01",
            "2026-04-01"
        ));
    }
}
