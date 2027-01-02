//! Journal queries: the source lines and authoritative effects asked for, with the cut they were read at and whether the
//! range is complete.

pub struct Page {
    pub lines: Vec<String>,
    pub cut: String,
    pub complete_range: bool,
}

pub fn query(
    lines: &[(&str, &str)],
    from: &str,
    to: &str,
    cut: &str,
    last_sequence_read: &str,
) -> Page {
    Page {
        lines: lines
            .iter()
            .filter(|(_, on)| *on >= from && *on <= to)
            .map(|(id, _)| (*id).to_owned())
            .collect(),
        cut: cut.into(),
        complete_range: last_sequence_read >= to,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_range_says_whether_it_is_complete() {
        let page = query(
            &[("je-1/1", "2027-01-05"), ("je-2/1", "2027-02-01")],
            "2027-01-01",
            "2027-01-31",
            "c9",
            "2027-01-31",
        );
        assert_eq!(page.lines, vec!["je-1/1".to_string()]);
        assert!(page.complete_range);
    }
}
