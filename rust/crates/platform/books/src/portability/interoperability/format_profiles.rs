//! The outside formats a Book can be exported to or read from, each with what it covers.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatProfile {
    /// The Book container itself.
    Container,
    /// Journal lines as CSV, for a spreadsheet or another ledger.
    JournalCsv,
}

impl FormatProfile {
    pub fn carries_everything(self) -> bool {
        self == FormatProfile::Container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_csv_is_not_the_whole_book() {
        assert!(FormatProfile::Container.carries_everything());
        assert!(!FormatProfile::JournalCsv.carries_everything());
    }
}
