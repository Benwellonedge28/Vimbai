//! One category, in one edition of its scheme.

use crate::codes::ClassificationCode;
use crate::identity::ConceptId;
use crate::ClassificationError;

/// A label in a language, written as a tag such as `en`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Label {
    pub language: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConceptStatus {
    Active,
    /// No longer to be used, and what to use instead when the scheme says.
    Deprecated {
        replaced_by: Option<ConceptId>,
    },
}

/// A category: its identity, its code in this edition, what it is called and what it means. A label changed in a later edition does
/// not change this one, so an old report still reads with the words it was made with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassificationConcept {
    id: ConceptId,
    code: ClassificationCode,
    labels: Vec<Label>,
    definition: Option<String>,
    status: ConceptStatus,
}

impl ClassificationConcept {
    pub fn new(id: ConceptId, code: ClassificationCode) -> Self {
        Self {
            id,
            code,
            labels: Vec::new(),
            definition: None,
            status: ConceptStatus::Active,
        }
    }

    /// One label for each language.
    pub fn labelled(mut self, language: &str, text: &str) -> Result<Self, ClassificationError> {
        let tag = language.trim();
        let readable = (2..=35).contains(&tag.len())
            && tag
                .split('-')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()));
        let text = text.trim();
        if !readable {
            return Err(ClassificationError::unreadable("a language tag", language));
        }
        if text.is_empty() || text.len() > 512 || text.chars().any(char::is_control) {
            return Err(ClassificationError::unreadable("a label", text));
        }
        if self.labels.iter().any(|held| held.language == tag) {
            return Err(ClassificationError::Definition(format!(
                "{} has a label in {tag} already",
                self.id
            )));
        }
        self.labels.push(Label {
            language: tag.to_owned(),
            text: text.to_owned(),
        });
        self.labels.sort();
        Ok(self)
    }

    #[must_use]
    pub fn meaning(mut self, definition: &str) -> Self {
        let definition = definition.trim();
        self.definition = (!definition.is_empty()).then(|| definition.to_owned());
        self
    }

    #[must_use]
    pub fn deprecated(mut self, replaced_by: Option<ConceptId>) -> Self {
        self.status = ConceptStatus::Deprecated { replaced_by };
        self
    }

    pub fn id(&self) -> &ConceptId {
        &self.id
    }

    pub fn code(&self) -> &ClassificationCode {
        &self.code
    }

    pub fn labels(&self) -> &[Label] {
        &self.labels
    }

    pub fn label(&self, language: &str) -> Option<&str> {
        self.labels
            .iter()
            .find(|one| one.language == language)
            .map(|one| one.text.as_str())
    }

    pub fn definition(&self) -> Option<&str> {
        self.definition.as_deref()
    }

    pub fn status(&self) -> &ConceptStatus {
        &self.status
    }
}
