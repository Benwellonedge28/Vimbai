//! Work done offline is joined to the server's answer by its operation, the exact content sent and where it came from. An answer that
//! differs in any of the three is not the answer to this work.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub operation: String,
    pub content: String,
    pub namespace: String,
}

pub fn answers(origin: &Origin, answer_for: &Origin) -> bool {
    origin == answer_for
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_for_edited_content_is_not_the_answer_to_the_original() {
        let sent = Origin {
            operation: "op".into(),
            content: "d1".into(),
            namespace: "phone".into(),
        };
        assert!(answers(&sent, &sent.clone()));
        assert!(!answers(
            &sent,
            &Origin {
                content: "d2".into(),
                ..sent.clone()
            }
        ));
        assert!(!answers(
            &sent,
            &Origin {
                namespace: "tablet".into(),
                ..sent.clone()
            }
        ));
    }
}
