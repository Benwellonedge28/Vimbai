//! A restoration report keeps the scope restored and the snapshot asked for as separate fields; neither makes a new
//! active generation of the Book.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestorationReport {
    pub scope: String,
    pub requested_snapshot: String,
}

pub fn active_generation_after(current: u64, _report: &RestorationReport) -> u64 {
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restore_report_does_not_move_the_generation() {
        let report = RestorationReport {
            scope: "book-b".into(),
            requested_snapshot: "s-3".into(),
        };
        assert_eq!(active_generation_after(9, &report), 9);
    }
}
