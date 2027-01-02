//! Provenance: links each decision and posting receipt back to the facts behind it, as they stood at the effective and
//! recorded cut the decision used.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub fact: (String, u32),
    pub decision: String,
    pub receipt: Option<String>,
    pub effective_on: String,
    pub recorded_at: String,
}

/// The links that explain a receipt, as known at a recorded cut.
pub fn explain<'a>(links: &'a [Link], receipt: &str, recorded_cut: &str) -> Vec<&'a Link> {
    links
        .iter()
        .filter(|link| {
            link.receipt.as_deref() == Some(receipt) && link.recorded_at.as_str() <= recorded_cut
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_link_is_not_read_back_into_an_earlier_cut() {
        let links = vec![
            Link {
                fact: ("f".into(), 1),
                decision: "d1".into(),
                receipt: Some("r".into()),
                effective_on: "2027-01-01".into(),
                recorded_at: "2027-01-01T10".into(),
            },
            Link {
                fact: ("g".into(), 1),
                decision: "d2".into(),
                receipt: Some("r".into()),
                effective_on: "2027-01-01".into(),
                recorded_at: "2027-01-05T10".into(),
            },
        ];
        assert_eq!(explain(&links, "r", "2027-01-02T00").len(), 1);
        assert_eq!(explain(&links, "r", "2027-01-06T00").len(), 2);
    }
}
