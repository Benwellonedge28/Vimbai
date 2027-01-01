//! What became of a request, kept to four answers that are never merged: committed, shown not applied, refused with a reason, or unknown.
//! A timeout is unknown, not refused.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    VerifiedCommitted { receipt: String },
    VerifiedNotApplied,
    Rejected { code: String },
    Unknown,
}

impl Outcome {
    pub fn code(&self) -> &'static str {
        match self {
            Self::VerifiedCommitted { .. } => "committed",
            Self::VerifiedNotApplied => "not_applied",
            Self::Rejected { .. } => "rejected",
            Self::Unknown => "unknown",
        }
    }

    pub fn read(code: &str, detail: &str) -> Option<Self> {
        match code {
            "committed" => Some(Self::VerifiedCommitted {
                receipt: detail.to_owned(),
            }),
            "not_applied" => Some(Self::VerifiedNotApplied),
            "rejected" => Some(Self::Rejected {
                code: detail.to_owned(),
            }),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_and_unknown_come_back_as_themselves() {
        for one in [
            Outcome::Rejected {
                code: "ledger.unbalanced".into(),
            },
            Outcome::Unknown,
            Outcome::VerifiedNotApplied,
        ] {
            let detail = match &one {
                Outcome::Rejected { code } => code.clone(),
                _ => String::new(),
            };
            assert_eq!(Outcome::read(one.code(), &detail), Some(one));
        }
        assert_eq!(Outcome::read("timeout", ""), None);
    }
}
