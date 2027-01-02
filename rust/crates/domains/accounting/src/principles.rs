//! Accounting principles: the concepts, assumptions, conventions, recognition, measurement and presentation rules a
//! Book's selected rule set applies. This module coordinates them for one decision and writes no journal. Every
//! evaluation first checks that its input is scoped to this Book, this rule revision and this cutoff, and answers with
//! the rule, the configuration edition, the evidence it covered and its cutoff. Only a qualified answer may go on to the
//! next stage; a filed or posted state needs its own authoritative evidence.

pub mod applicability;
pub mod assumptions;
pub mod conceptual_framework;
pub mod conflicts;
pub mod conventions;
pub mod evaluation;
pub mod evidence;
pub mod measurement;
pub mod precedence;
pub mod presentation;
pub mod qualitative;
pub mod recognition;
pub mod registry;

/// A piece of evidence, with the role it plays and the Book and revision it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRef {
    pub id: String,
    pub role: String,
    pub book: String,
    pub revision: String,
}

impl EvidenceRef {
    pub fn new(id: &str, role: &str, book: &str) -> EvidenceRef {
        EvidenceRef {
            id: id.into(),
            role: role.into(),
            book: book.into(),
            revision: "r1".into(),
        }
    }
}

/// The scoped input every principle is evaluated against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub book: String,
    pub rule: String,
    pub edition: String,
    pub cutoff: String,
    pub evidence: Vec<EvidenceRef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Qualification {
    Qualified,
    Unqualified(String),
    PendingEvidence(Vec<String>),
    PendingConfiguration(Vec<String>),
    Conflict(Vec<String>),
}

/// A principle's answer, carrying what it was decided under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub rule: String,
    pub edition: String,
    pub coverage: Vec<String>,
    pub cutoff: String,
    pub qualification: Qualification,
}

impl Outcome {
    pub fn proceeds(&self) -> bool {
        self.qualification == Qualification::Qualified
    }
}

impl Scope {
    pub fn new(book: &str, rule: &str, cutoff: &str, evidence: Vec<EvidenceRef>) -> Scope {
        Scope {
            book: book.into(),
            rule: rule.into(),
            edition: "e1".into(),
            cutoff: cutoff.into(),
            evidence,
        }
    }

    /// Check the scope, then whether every required role is covered by evidence from this Book. Evidence from another
    /// Book never counts, even with the same numbers.
    pub fn qualify(&self, required_roles: &[&str]) -> Outcome {
        let qualification = if self.book.trim().is_empty()
            || self.rule.trim().is_empty()
            || self.cutoff.trim().is_empty()
        {
            Qualification::PendingConfiguration(vec!["book, rule and cutoff".into()])
        } else if let Some(foreign) = self
            .evidence
            .iter()
            .find(|held| held.book != self.book && required_roles.contains(&held.role.as_str()))
        {
            Qualification::Unqualified(format!(
                "{} comes from {}, not {}.",
                foreign.id, foreign.book, self.book
            ))
        } else {
            let missing: Vec<String> = required_roles
                .iter()
                .filter(|role| !self.has(role))
                .map(|role| (*role).to_owned())
                .collect();
            if missing.is_empty() {
                Qualification::Qualified
            } else {
                Qualification::PendingEvidence(missing)
            }
        };
        self.answer(qualification)
    }

    pub fn has(&self, role: &str) -> bool {
        self.evidence
            .iter()
            .any(|held| held.role == role && held.book == self.book)
    }

    pub fn answer(&self, qualification: Qualification) -> Outcome {
        Outcome {
            rule: self.rule.clone(),
            edition: self.edition.clone(),
            coverage: self
                .evidence
                .iter()
                .filter(|held| held.book == self.book)
                .map(|held| held.id.clone())
                .collect(),
            cutoff: self.cutoff.clone(),
            qualification,
        }
    }

    /// Qualify, then apply a further check only when the evidence is in order.
    pub fn qualify_then(
        &self,
        required_roles: &[&str],
        then: impl FnOnce() -> Qualification,
    ) -> Outcome {
        let first = self.qualify(required_roles);
        if first.proceeds() {
            self.answer(then())
        } else {
            first
        }
    }
}

#[cfg(test)]
pub(crate) fn scope(roles: &[&str]) -> Scope {
    Scope::new(
        "book-b",
        "rule-1",
        "2027-01-31",
        roles
            .iter()
            .enumerate()
            .map(|(index, role)| EvidenceRef::new(&format!("ev-{index}"), role, "book-b"))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_from_another_book_never_qualifies() {
        let mut borrowed = scope(&[]);
        borrowed
            .evidence
            .push(EvidenceRef::new("ev-x", "invoice", "book-c"));
        assert!(matches!(
            borrowed.qualify(&["invoice"]).qualification,
            Qualification::Unqualified(_)
        ));
        assert!(scope(&["invoice"]).qualify(&["invoice"]).proceeds());
        assert_eq!(
            scope(&[]).qualify(&["invoice"]).qualification,
            Qualification::PendingEvidence(vec!["invoice".into()])
        );
        let answer = scope(&["invoice"]).qualify(&["invoice"]);
        assert_eq!(
            (
                answer.rule.as_str(),
                answer.edition.as_str(),
                answer.cutoff.as_str()
            ),
            ("rule-1", "e1", "2027-01-31")
        );
    }
}
