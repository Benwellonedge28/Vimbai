//! Public assets: accounted for from accepted control and approved measurement. Title and custody are not inferred; an
//! asset with a valuation and no ownership evidence keeps its valuation and an unknown title.

#[derive(Debug, PartialEq, Eq)]
pub enum Title {
    Evidenced(String),
    Unknown,
}

pub fn title(ownership_evidence: Option<&str>, _has_valuation: bool) -> Title {
    ownership_evidence.map_or(Title::Unknown, |evidence| Title::Evidenced(evidence.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valuation_is_not_title() {
        assert_eq!(title(None, true), Title::Unknown);
    }
}
