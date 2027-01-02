//! Completing year end: the original closing outcome and the opening validation are reconciled. If the reply was lost
//! after the close committed, the original journal is found and reused; a second close is never issued.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Completion {
    Complete { journal: String },
    SubmitClose,
    OpeningNotValidated,
}

pub fn complete(
    committed: &BTreeMap<String, String>,
    close_id: &str,
    opening_valid: bool,
) -> Completion {
    match committed.get(close_id) {
        Some(journal) if opening_valid => Completion::Complete {
            journal: journal.clone(),
        },
        Some(_) => Completion::OpeningNotValidated,
        None => Completion::SubmitClose,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_reply_finds_the_original_close() {
        let committed =
            BTreeMap::from([("close:book-b:FY2027".to_string(), "J-close".to_string())]);
        assert_eq!(
            complete(&committed, "close:book-b:FY2027", true),
            Completion::Complete {
                journal: "J-close".into()
            }
        );
        assert_eq!(
            complete(&committed, "close:book-b:FY2027", false),
            Completion::OpeningNotValidated
        );
        assert_eq!(
            complete(&BTreeMap::new(), "close:book-b:FY2027", true),
            Completion::SubmitClose
        );
    }
}
