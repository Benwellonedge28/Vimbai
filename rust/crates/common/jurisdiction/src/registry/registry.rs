//! The register.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use vimbai_common::validation::{WorkBudget, WorkCost};

use super::{RegistryBuilder, RegistrySnapshotId};
use crate::authorities::{AuthorityDefinition, AuthorityKind, AuthoritySuccession};
use crate::definition::JurisdictionDefinition;
use crate::identity::{AuthorityId, JurisdictionId};
use crate::recognition::{claims_about, RecognitionClaim};
use crate::relationships::Relationship;
use crate::temporal::TemporalQuery;
use crate::JurisdictionError;

/// Every place and relationship of one edition. It cannot change; an addition makes another register with another snapshot identity.
#[derive(Clone, Debug)]
pub struct JurisdictionRegistry {
    pub(super) edition: String,
    pub(super) definitions: Vec<JurisdictionDefinition>,
    pub(super) relationships: Vec<Relationship>,
    pub(super) authorities: Vec<AuthorityDefinition>,
    pub(super) successions: Vec<AuthoritySuccession>,
    pub(super) claims: Vec<RecognitionClaim>,
    pub(super) by_place: BTreeMap<JurisdictionId, Vec<usize>>,
    pub(super) by_code: BTreeMap<String, Vec<(usize, usize)>>,
    pub(super) snapshot: RegistrySnapshotId,
}

impl JurisdictionRegistry {
    pub fn edition(&self) -> &str {
        &self.edition
    }

    pub fn snapshot_id(&self) -> &RegistrySnapshotId {
        &self.snapshot
    }

    /// Every revision, in the order of the places and then of the revisions.
    pub fn definitions(&self) -> &[JurisdictionDefinition] {
        &self.definitions
    }

    pub fn relationships(&self) -> &[Relationship] {
        &self.relationships
    }

    /// Every revision of every authority, in the order of their identities.
    pub fn authorities(&self) -> &[AuthorityDefinition] {
        &self.authorities
    }

    pub fn successions(&self) -> &[AuthoritySuccession] {
        &self.successions
    }

    pub fn claims(&self) -> &[RecognitionClaim] {
        &self.claims
    }

    /// The authorities of a place on the day, as known then, that do this work when one is named.
    pub fn authorities_of(
        &self,
        place: &JurisdictionId,
        kind: Option<AuthorityKind>,
        query: TemporalQuery,
    ) -> Vec<&AuthorityDefinition> {
        self.authorities
            .iter()
            .filter(|one| one.place() == place && query.sees(one.existence(), one.known_period()))
            .filter(|one| kind.is_none_or(|kind| one.does(kind)))
            .collect()
    }

    /// The authority with this identity on the day, as known then.
    pub fn authority(
        &self,
        id: &AuthorityId,
        query: TemporalQuery,
    ) -> Result<Option<&AuthorityDefinition>, JurisdictionError> {
        let all: Vec<&AuthorityDefinition> = self
            .authorities
            .iter()
            .filter(|one| one.id() == id)
            .collect();
        if all.is_empty() {
            return Err(JurisdictionError::Unknown(id.to_string()));
        }
        Ok(all
            .into_iter()
            .find(|one| query.sees(one.existence(), one.known_period())))
    }

    /// Every position taken on a place on the day, side by side.
    pub fn claims_about(
        &self,
        place: &JurisdictionId,
        query: TemporalQuery,
    ) -> Vec<&RecognitionClaim> {
        claims_about(&self.claims, place, query)
    }

    /// Every place, each once.
    pub fn places(&self) -> impl Iterator<Item = &JurisdictionId> {
        self.by_place.keys()
    }

    /// Every revision of a place, oldest first.
    pub fn revisions(
        &self,
        place: &JurisdictionId,
    ) -> Result<Vec<&JurisdictionDefinition>, JurisdictionError> {
        let held = self
            .by_place
            .get(place)
            .ok_or_else(|| JurisdictionError::Unknown(place.to_string()))?;
        Ok(held.iter().map(|&at| &self.definitions[at]).collect())
    }

    /// The revision that answers for a place on the day asked, as known then. `None` when the place did not exist that day, or the
    /// register did not know it yet; an error when the register has never heard of it.
    pub fn in_effect(
        &self,
        place: &JurisdictionId,
        query: TemporalQuery,
    ) -> Result<Option<&JurisdictionDefinition>, JurisdictionError> {
        Ok(self
            .revisions(place)?
            .into_iter()
            .find(|one| query.sees(one.existence(), one.known_period())))
    }

    /// The revision known on the day asked, whatever days it speaks of: the one to name a place by when it no longer exists.
    pub fn latest_known(
        &self,
        place: &JurisdictionId,
        query: TemporalQuery,
    ) -> Result<Option<&JurisdictionDefinition>, JurisdictionError> {
        Ok(self
            .revisions(place)?
            .into_iter()
            .filter(|one| query.knows(one.known_period()))
            .max_by_key(|one| (one.existence().until().is_none(), one.existence().until())))
    }
}

/// The register that comes with the program: Vimbai's own table of countries and territories. It needs no network and no file.
pub fn bundled() -> &'static JurisdictionRegistry {
    static BUNDLED: OnceLock<JurisdictionRegistry> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        put_together().expect("the places that come with the program agree with each other")
    })
}

/// The edition of the register that comes with the program.
pub const BUNDLED_EDITION: &str = "vimbai-2026-12-28";

fn put_together() -> Result<JurisdictionRegistry, JurisdictionError> {
    let mut builder = RegistryBuilder::new(BUNDLED_EDITION);
    for one in crate::countries::every_country()? {
        builder = builder.place(one);
    }
    for one in crate::historical::every_succession()? {
        builder = builder.relationship(one);
    }
    builder.build(&mut WorkBudget::new(WorkCost::work(10_000_000)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn the_register_that_comes_with_the_program_knows_zimbabwe_and_what_came_before_it() {
        let register = bundled();
        let zimbabwe = JurisdictionId::read("vimbai/zw").expect("an identity");
        let rhodesia = JurisdictionId::read("vimbai/rh").expect("an identity");
        let on = |text: &str| TemporalQuery::on(day(text));
        assert!(register
            .in_effect(&zimbabwe, on("1979-12-31"))
            .expect("known")
            .is_none());
        let today = register
            .in_effect(&zimbabwe, on("2026-12-28"))
            .expect("known")
            .expect("in effect");
        assert_eq!(today.name_on(day("2026-12-28"), "en"), Some("Zimbabwe"));
        let before = register
            .in_effect(&rhodesia, on("1979-12-31"))
            .expect("known")
            .expect("in effect");
        assert_eq!(
            before.name_on(day("1979-12-31"), "en"),
            Some("Southern Rhodesia")
        );
        assert!(register
            .revisions(&JurisdictionId::read("vimbai/qq").expect("an identity"))
            .is_err());
        assert!(register.snapshot_id().as_str().starts_with("sha256:"));
        assert!(register.places().count() > 240);
    }
}
