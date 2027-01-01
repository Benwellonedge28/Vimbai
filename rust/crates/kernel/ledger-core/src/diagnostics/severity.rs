//! How much a finding matters, kept apart from how well it is known. A high finding that is only inferred stays inferred; an unknown is
//! never reported as an observed failure.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceGrade {
    /// Seen in the records themselves.
    Observed,
    /// Worked out from other facts.
    Inferred,
    /// Not known either way.
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub code: String,
    pub severity: Severity,
    pub grade: EvidenceGrade,
}

impl Finding {
    /// `code|severity|grade`, each by a fixed word.
    pub fn written(&self) -> String {
        let severity = match self.severity {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
            Severity::Critical => "critical",
        };
        let grade = match self.grade {
            EvidenceGrade::Observed => "observed",
            EvidenceGrade::Inferred => "inferred",
            EvidenceGrade::Unknown => "unknown",
        };
        format!("{}|{severity}|{grade}", self.code)
    }

    pub fn read(text: &str) -> Option<Self> {
        let mut parts = text.rsplitn(3, '|');
        let grade = match parts.next()? {
            "observed" => EvidenceGrade::Observed,
            "inferred" => EvidenceGrade::Inferred,
            "unknown" => EvidenceGrade::Unknown,
            _ => return None,
        };
        let severity = match parts.next()? {
            "info" => Severity::Info,
            "warning" => Severity::Warning,
            "error" => Severity::Error,
            "critical" => Severity::Critical,
            _ => return None,
        };
        Some(Self {
            code: parts.next()?.to_owned(),
            severity,
            grade,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_findings_of_the_same_severity_keep_their_own_grades() {
        let seen = Finding {
            code: "ledger.unbalanced".into(),
            severity: Severity::Critical,
            grade: EvidenceGrade::Observed,
        };
        let guessed = Finding {
            grade: EvidenceGrade::Unknown,
            ..seen.clone()
        };
        assert_eq!(Finding::read(&seen.written()), Some(seen.clone()));
        assert_eq!(Finding::read(&guessed.written()), Some(guessed.clone()));
        assert_ne!(seen, guessed);
        assert_eq!(Finding::read("x|loud|observed"), None);
    }
}
