//! The cut to restore to: the latest cut of that Book and generation at or before the time asked, with the type it had
//! then.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub book: String,
    pub generation: u64,
    pub at: String,
    pub through_sequence: i64,
}

pub fn at_or_before<'a>(
    cuts: &'a [Cut],
    book: &str,
    generation: u64,
    time: &str,
) -> Option<&'a Cut> {
    cuts.iter()
        .filter(|cut| cut.book == book && cut.generation == generation && cut.at.as_str() <= time)
        .max_by(|a, b| a.at.cmp(&b.at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cut_is_the_latest_at_or_before_the_time() {
        let cut = |at: &str, seq| Cut {
            book: "b".into(),
            generation: 1,
            at: at.into(),
            through_sequence: seq,
        };
        let cuts = [
            cut("2027-01-01", 10),
            cut("2027-01-15", 20),
            cut("2027-02-01", 30),
        ];
        assert_eq!(
            at_or_before(&cuts, "b", 1, "2027-01-20")
                .unwrap()
                .through_sequence,
            20
        );
        assert!(at_or_before(&cuts, "b", 2, "2027-01-20").is_none());
    }
}
