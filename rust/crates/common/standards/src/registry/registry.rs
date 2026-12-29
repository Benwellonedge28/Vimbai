//! Bodies, standards, editions and adoptions, checked together.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_jurisdiction::identity::JurisdictionId;

use crate::adoption::AdoptionRecord;
use crate::authorities::IssuingBody;
use crate::definitions::Standard;
use crate::editions::{edition_for, EditionChoice, StandardEdition};
use crate::identity::{AuthorityId, EditionId, StandardId};
use crate::licensing::DistributionRights;
use crate::StandardsError;

/// The edition of the standards that come with the program.
pub const BUNDLED_EDITION: &str = "vimbai-standards-2026-12-29";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardsRegistry {
    edition: String,
    bodies: BTreeMap<AuthorityId, IssuingBody>,
    standards: BTreeMap<StandardId, Standard>,
    editions: Vec<StandardEdition>,
    adoptions: Vec<AdoptionRecord>,
}

impl StandardsRegistry {
    /// Every standard's issuer is held, every edition's standard is held, no edition is written twice, no two editions of one standard
    /// apply from the same day, and every adoption names an edition held.
    pub fn build(
        edition: &str,
        bodies: Vec<IssuingBody>,
        standards: Vec<Standard>,
        editions: Vec<StandardEdition>,
        adoptions: Vec<AdoptionRecord>,
    ) -> Result<Self, StandardsError> {
        let mut by_body = BTreeMap::new();
        for one in bodies {
            let id = one.id.clone();
            if by_body.insert(id.clone(), one).is_some() {
                return Err(StandardsError::Conflict(format!(
                    "the body {id} is written twice"
                )));
            }
        }
        let mut by_standard = BTreeMap::new();
        for one in standards {
            if let Some(issuer) = &one.issuer {
                if !by_body.contains_key(issuer) {
                    return Err(StandardsError::Definition(format!(
                        "{} names the body {issuer}, which is not held",
                        one.id
                    )));
                }
            }
            let id = one.id.clone();
            if by_standard.insert(id.clone(), one).is_some() {
                return Err(StandardsError::Conflict(format!(
                    "the standard {id} is written twice"
                )));
            }
        }
        let mut seen: BTreeSet<&EditionId> = BTreeSet::new();
        let mut starts: BTreeSet<(&StandardId, CivilDate)> = BTreeSet::new();
        for one in &editions {
            if !by_standard.contains_key(one.id.standard()) {
                return Err(StandardsError::Definition(format!(
                    "the edition {} is of a standard not held",
                    one.id
                )));
            }
            if !seen.insert(&one.id) {
                return Err(StandardsError::Conflict(format!(
                    "the edition {} is written twice",
                    one.id
                )));
            }
            if !starts.insert((one.id.standard(), one.applies_from)) {
                return Err(StandardsError::Conflict(format!(
                    "two editions of {} apply from {}; one must be chosen",
                    one.id.standard(),
                    one.applies_from
                )));
            }
        }
        for one in &adoptions {
            if !seen.contains(&one.edition) {
                return Err(StandardsError::Definition(format!(
                    "an adoption names {}, which is not held",
                    one.edition
                )));
            }
        }
        Ok(Self {
            edition: edition.to_owned(),
            bodies: by_body,
            standards: by_standard,
            editions,
            adoptions,
        })
    }

    /// The IFRS for SMEs Accounting Standard and its three editions, by reference only. More standards are data to add.
    pub fn bundled() -> Self {
        let day = |text: &str| read_date(text).expect("a bundled date");
        let iasb = AuthorityId::read("ifrs/iasb").expect("an id");
        let smes = StandardId::read("ifrs/ifrs-for-smes").expect("an id");
        // the month each was issued is known; the day is not held, so none is written
        let edition = |label: &str, applies: &str, source: &str| {
            StandardEdition::new(
                EditionId::new(smes.clone(), label).expect("an edition"),
                None,
                day(applies),
                source,
            )
            .expect("a bundled edition")
        };
        Self::build(
            BUNDLED_EDITION,
            vec![
                IssuingBody::new(iasb.clone(), "International Accounting Standards Board")
                    .expect("a body"),
            ],
            vec![Standard::new(
                smes.clone(),
                "IFRS for SMEs Accounting Standard",
                Some(iasb),
                DistributionRights::CitationOnly,
            )
            .expect("a standard")],
            vec![
                edition("2009", "2009-07-09", "IFRS Foundation: first edition, issued July 2009 with no effective date of its own"),
                edition("2015", "2017-01-01", "IFRS Foundation: second edition, issued May 2015, for periods beginning on or after 1 January 2017"),
                edition("2025", "2027-01-01", "IFRS Foundation: third edition, issued February 2025, for periods beginning on or after 1 January 2027"),
            ],
            Vec::new(),
        )
        .expect("the bundled standards")
    }

    /// The register with a Book's own basis added, such as its own cash basis or a standard it names that the register does not hold.
    /// It is checked whole, and the register in use is left as it was.
    pub fn with_own(
        &self,
        standard: Standard,
        editions: Vec<StandardEdition>,
    ) -> Result<Self, StandardsError> {
        if !standard.id.is_book_own() {
            return Err(StandardsError::Definition(format!(
                "a Book's own basis is written book/…, not {}",
                standard.id
            )));
        }
        let mut standards: Vec<Standard> = self.standards.values().cloned().collect();
        standards.push(standard);
        let mut all = self.editions.clone();
        all.extend(editions);
        Self::build(
            &self.edition,
            self.bodies.values().cloned().collect(),
            standards,
            all,
            self.adoptions.clone(),
        )
    }

    pub fn edition(&self) -> &str {
        &self.edition
    }

    pub fn standards(&self) -> impl Iterator<Item = &Standard> {
        self.standards.values()
    }

    pub fn standard(&self, id: &StandardId) -> Result<&Standard, StandardsError> {
        self.standards
            .get(id)
            .ok_or_else(|| StandardsError::Unknown(id.to_string()))
    }

    pub fn body(&self, id: &AuthorityId) -> Result<&IssuingBody, StandardsError> {
        self.bodies
            .get(id)
            .ok_or_else(|| StandardsError::Unknown(id.to_string()))
    }

    pub fn editions_of<'a>(
        &'a self,
        id: &'a StandardId,
    ) -> impl Iterator<Item = &'a StandardEdition> + 'a {
        self.editions
            .iter()
            .filter(move |one| one.id.standard() == id)
    }

    pub fn find_edition(&self, id: &EditionId) -> Result<&StandardEdition, StandardsError> {
        self.editions
            .iter()
            .find(|one| &one.id == id)
            .ok_or_else(|| StandardsError::Unknown(id.to_string()))
    }

    /// The edition of a standard that applies to a period beginning on a day, as known on another.
    pub fn applicable(
        &self,
        id: &StandardId,
        period_start: CivilDate,
        known_on: CivilDate,
    ) -> Result<EditionChoice<'_>, StandardsError> {
        self.standard(id)?;
        edition_for(id, &self.editions, period_start, known_on)
    }

    /// The adoptions that apply in a place on a day. An adoption made but not yet applying is not among them.
    pub fn adopted_in(&self, place: &JurisdictionId, day: CivilDate) -> Vec<&AdoptionRecord> {
        self.adoptions
            .iter()
            .filter(|one| &one.place == place && one.applies_from <= day)
            .collect()
    }
}
