//! Writing an export as a stream. It keeps the component scope asked for, and until the trailer is written and a
//! receipt comes back it is partial, not published.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub scope: Vec<String>,
    pub segments_written: usize,
    pub segments_total: usize,
    pub trailer_written: bool,
}

pub fn state(progress: &Progress, receipt: bool) -> &'static str {
    if progress.segments_written == progress.segments_total && progress.trailer_written && receipt {
        "published"
    } else {
        "partial"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_without_its_receipt_is_partial() {
        let progress = Progress {
            scope: vec!["ledger".into()],
            segments_written: 2,
            segments_total: 2,
            trailer_written: true,
        };
        assert_eq!(state(&progress, false), "partial");
        assert_eq!(state(&progress, true), "published");
    }
}
