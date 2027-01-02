//! A standard's text is its publisher's. Without permission only a citation is given.

use crate::definitions::Standard;
use crate::editions::StandardEdition;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistributionRights {
    /// Only its title, publisher, edition and dates may be shown.
    CitationOnly,
    /// Its owner has given permission to show its text.
    TextPermitted,
}

/// What may be shown of an edition: who issued what, which edition and when. It never carries the standard's text, whatever the
/// rights, because the register holds none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citation {
    pub title: String,
    pub issuer: Option<String>,
    pub edition: String,
    pub published: Option<String>,
    pub applies_from: String,
    pub text_permitted: bool,
}

pub fn citation(
    standard: &Standard,
    issuer_name: Option<&str>,
    edition: &StandardEdition,
) -> Citation {
    Citation {
        title: standard.title.clone(),
        issuer: issuer_name.map(str::to_owned),
        edition: edition.id.label().to_owned(),
        published: edition.published.map(|day| day.to_string()),
        applies_from: edition.applies_from.to_string(),
        text_permitted: standard.rights == DistributionRights::TextPermitted,
    }
}
