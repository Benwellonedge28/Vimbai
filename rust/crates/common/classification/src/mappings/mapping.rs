//! One source category and what it maps to in another scheme.

use std::collections::BTreeSet;

use crate::registry::ClassificationReference;
use crate::ClassificationError;

/// How a target stands to the source. None of these says the two are the same thing unless it is `Exact`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MappingRelation {
    Exact,
    Close,
    /// The target is wider than the source.
    Broader,
    /// The target is narrower than the source.
    Narrower,
    Related,
    /// Part of the source falls in the target.
    Partial,
}

impl MappingRelation {
    pub fn name(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Close => "close",
            Self::Broader => "broader",
            Self::Narrower => "narrower",
            Self::Related => "related",
            Self::Partial => "partial",
        }
    }
}

/// A share of a whole in millionths, so a weight is exact and never a floating point number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Share(pub u32);

/// The whole, one million millionths.
pub const WHOLE: Share = Share(1_000_000);

/// A source category and its targets in one edition of another scheme. Weights, when the source gives them, say how much of the
/// source falls in each target; they are evidence to plan with, not an instruction to move money.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConceptMapping {
    source: ClassificationReference,
    targets: Vec<(ClassificationReference, MappingRelation)>,
    weights: Option<Vec<Share>>,
    evidence: String,
}

impl ConceptMapping {
    /// A mapping with its targets in the order the source gave them. A source may not map to itself, every target is in one edition,
    /// and no target appears twice.
    pub fn new(
        source: ClassificationReference,
        targets: Vec<(ClassificationReference, MappingRelation)>,
        evidence: &str,
    ) -> Result<Self, ClassificationError> {
        if targets.is_empty() {
            return Err(ClassificationError::Definition(format!(
                "a mapping of {source} names no target; a category with no counterpart is left unmapped, not mapped to nothing"
            )));
        }
        let editions: BTreeSet<_> = targets.iter().map(|(one, _)| &one.revision).collect();
        if editions.len() != 1 {
            return Err(ClassificationError::Definition(format!(
                "the targets of {source} are in more than one edition"
            )));
        }
        if editions.contains(&source.revision) {
            return Err(ClassificationError::Definition(format!(
                "{source} is mapped into its own edition; links inside an edition are relationships"
            )));
        }
        let distinct: BTreeSet<_> = targets.iter().map(|(one, _)| one).collect();
        if distinct.len() != targets.len() {
            return Err(ClassificationError::Definition(format!(
                "a target of {source} is named twice"
            )));
        }
        if evidence.trim().is_empty() {
            return Err(ClassificationError::Definition(format!(
                "the mapping of {source} says nothing of where it comes from"
            )));
        }
        Ok(Self {
            source,
            targets,
            weights: None,
            evidence: evidence.trim().to_owned(),
        })
    }

    /// The share of the source in each target, in the order of the targets. The shares make exactly one whole.
    pub fn weighted(mut self, weights: Vec<Share>) -> Result<Self, ClassificationError> {
        if weights.len() != self.targets.len() {
            return Err(ClassificationError::Definition(format!(
                "{} weights for {} targets of {}",
                weights.len(),
                self.targets.len(),
                self.source
            )));
        }
        let total: u64 = weights.iter().map(|one| u64::from(one.0)).sum();
        if total != u64::from(WHOLE.0) || weights.iter().any(|one| one.0 == 0) {
            return Err(ClassificationError::Definition(format!(
                "the weights of {} make {total} millionths, not one whole with every share above nothing",
                self.source
            )));
        }
        self.weights = Some(weights);
        Ok(self)
    }

    pub fn source(&self) -> &ClassificationReference {
        &self.source
    }

    pub fn targets(&self) -> &[(ClassificationReference, MappingRelation)] {
        &self.targets
    }

    pub fn weights(&self) -> Option<&[Share]> {
        self.weights.as_deref()
    }

    pub fn evidence(&self) -> &str {
        &self.evidence
    }
}
