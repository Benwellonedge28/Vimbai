//! Posting time: the owner's recorded position and time, with the original effective date and receipt kept on their own.

pub struct Posted<'a> {
    pub sequence: u64,
    pub recorded_at: &'a str,
    pub effective: &'a str,
    pub receipt: &'a str,
}

pub fn after(entries: &[Posted], sequence: u64) -> usize {
    entries
        .iter()
        .filter(|entry| entry.sequence > sequence)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_orders_postings_not_effective_dates() {
        let entries = [
            Posted {
                sequence: 5,
                recorded_at: "2027-03-05",
                effective: "2027-02-28",
                receipt: "r5",
            },
            Posted {
                sequence: 4,
                recorded_at: "2027-03-01",
                effective: "2027-03-01",
                receipt: "r4",
            },
        ];
        assert_eq!(after(&entries, 4), 1);
    }
}
