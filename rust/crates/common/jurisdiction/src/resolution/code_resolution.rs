//! Which place a code means on a day.

use crate::registry::JurisdictionRegistry;
use crate::resolution::{Candidate, Resolution};
use crate::temporal::TemporalQuery;
use crate::JurisdictionError;

/// A code as given, with the list it comes from and that list's edition when the caller knows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeQuery {
    pub value: String,
    pub scheme: Option<String>,
    pub edition: Option<String>,
}

impl CodeQuery {
    pub fn code(value: &str) -> Self {
        Self {
            value: value.to_owned(),
            scheme: None,
            edition: None,
        }
    }

    #[must_use]
    pub fn in_list(mut self, scheme: &str, edition: Option<&str>) -> Self {
        self.scheme = Some(scheme.to_owned());
        self.edition = edition.map(str::to_owned);
        self
    }
}

/// The place this code means on the day, as the register knew it then. The code is compared exactly as written, so `12` does not
/// find `012`. A list or edition the register does not hold is an error, not an empty answer.
pub fn resolve_code(
    register: &JurisdictionRegistry,
    query: &CodeQuery,
    when: TemporalQuery,
) -> Result<Resolution, JurisdictionError> {
    if let Some(scheme) = &query.scheme {
        if !register.has_scheme(scheme, query.edition.as_deref()) {
            let edition = query
                .edition
                .as_deref()
                .map_or_else(String::new, |edition| format!(" {edition}"));
            return Err(JurisdictionError::EditionUnavailable(format!(
                "the list {scheme}{edition}"
            )));
        }
    }
    let mut now = Vec::new();
    let mut other_days = Vec::new();
    for found in register.with_code(&query.value) {
        let scheme = found.held.code.scheme();
        let wanted = query
            .scheme
            .as_deref()
            .is_none_or(|name| scheme.name() == name)
            && query
                .edition
                .as_deref()
                .is_none_or(|edition| scheme.edition() == Some(edition));
        if !wanted || !when.knows(found.place.known_period()) {
            continue;
        }
        let candidate = Candidate {
            place: found.place.jurisdiction().clone(),
            code: found.held.code.clone(),
            period: found.held.period,
        };
        if found.held.period.includes(when.day()) && found.place.existence().includes(when.day()) {
            now.push(candidate);
        } else {
            other_days.push(candidate);
        }
    }
    now.sort();
    now.dedup();
    other_days.sort();
    other_days.dedup();
    Ok(match now.len() {
        0 if other_days.is_empty() => Resolution::Unknown,
        0 => Resolution::HistoricalOnly(other_days),
        1 => Resolution::Resolved(now.remove(0)),
        _ => Resolution::Ambiguous(now),
    })
}

#[cfg(test)]
mod tests {
    use vimbai_common::validation::{WorkBudget, WorkCost};

    use super::*;
    use crate::definition::{JurisdictionDefinition, JurisdictionKind, JurisdictionName};
    use crate::identity::{
        CodeScheme, ExternalIdentifier, JurisdictionDefinitionId, JurisdictionId,
    };
    use crate::provenance::SourceReference;
    use crate::registry::{bundled, RegistryBuilder};
    use crate::temporal::{EffectivePeriod, KnownPeriod};
    use crate::tests::day;

    fn territory(key: &str, register: &str, edition: &str, code: &str) -> JurisdictionDefinition {
        let id = JurisdictionId::read(&format!("test/{key}")).expect("an identity");
        JurisdictionDefinition::new(
            JurisdictionDefinitionId::new(id, 1).expect("a revision"),
            JurisdictionKind::Subdivision,
            EffectivePeriod::ALWAYS,
            SourceReference::new("a test register").expect("a source"),
        )
        .and_then(|one| one.named(JurisdictionName::new("en", key, EffectivePeriod::ALWAYS)?))
        .and_then(|one| {
            let scheme = CodeScheme::new(register, Some(edition))?;
            one.coded(
                ExternalIdentifier::new(scheme, code)?,
                EffectivePeriod::ALWAYS,
            )
        })
        .expect("a territory")
    }

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost::work(100_000))
    }

    /// J1: two registers give the code 012 to different territories.
    #[test]
    fn the_same_code_in_two_lists_is_ambiguous_until_the_list_is_named() {
        let register = RegistryBuilder::new("test-1")
            .place(territory("alpha", "register-a", "S1", "012"))
            .place(territory("beta", "register-b", "S1", "012"))
            .build(&mut budget())
            .expect("a register");
        let today = TemporalQuery::on(day("2026-12-28"));
        let unqualified =
            resolve_code(&register, &CodeQuery::code("012"), today).expect("an answer");
        assert_eq!(unqualified.outcome(), "ambiguous");
        assert_eq!(unqualified.candidates().len(), 2);

        let qualified = CodeQuery::code("012").in_list("register-a", Some("S1"));
        match resolve_code(&register, &qualified, today).expect("an answer") {
            Resolution::Resolved(one) => {
                assert_eq!(one.place.to_string(), "test/alpha");
                assert_eq!(one.code.value(), "012", "the leading zero is kept");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(
            resolve_code(&register, &CodeQuery::code("12"), today).expect("an answer"),
            Resolution::Unknown
        );
        // J0: an edition that is not here is not an empty answer
        let elsewhere = CodeQuery::code("012").in_list("register-a", Some("E9"));
        assert!(matches!(
            resolve_code(&register, &elsewhere, today),
            Err(JurisdictionError::EditionUnavailable(_))
        ));
    }

    #[test]
    fn a_code_of_a_place_that_no_longer_exists_is_found_only_for_its_own_days() {
        let register = bundled();
        let rh = CodeQuery::code("RH").in_list(CodeScheme::ALPHA2, None);
        let then =
            resolve_code(register, &rh, TemporalQuery::on(day("1975-06-01"))).expect("an answer");
        assert_eq!(then.outcome(), "resolved");
        let now =
            resolve_code(register, &rh, TemporalQuery::on(day("2026-12-28"))).expect("an answer");
        assert_eq!(now.outcome(), "historical_only");
        assert_eq!(now.candidates()[0].place.to_string(), "vimbai/rh");
        let zw = resolve_code(
            register,
            &CodeQuery::code("ZW"),
            TemporalQuery::on(day("1975-06-01")),
        )
        .expect("an answer");
        assert_eq!(
            zw.outcome(),
            "historical_only",
            "Zimbabwe did not exist yet"
        );
    }

    /// J3: recorded on 1 March, in effect from 1 April.
    #[test]
    fn a_register_as_known_before_a_change_does_not_know_it() {
        let place = territory("gamma", "register-a", "S2", "077");
        let id = place.id().clone();
        let later = JurisdictionDefinition::new(
            JurisdictionDefinitionId::new(id.jurisdiction().clone(), 2).expect("a revision"),
            JurisdictionKind::Subdivision,
            EffectivePeriod::new(Some(day("2026-04-01")), None).expect("a period"),
            SourceReference::new("a notice of 1 March").expect("a source"),
        )
        .and_then(|one| {
            one.coded(
                ExternalIdentifier::new(CodeScheme::new("register-a", Some("S2"))?, "078")?,
                EffectivePeriod::new(Some(day("2026-04-01")), None)?,
            )
        })
        .expect("a revision")
        .known(KnownPeriod::new(Some(day("2026-03-01")), None).expect("a period"));
        let earlier = JurisdictionDefinition::new(
            id,
            JurisdictionKind::Subdivision,
            EffectivePeriod::new(None, Some(day("2026-04-01"))).expect("a period"),
            SourceReference::new("a test register").expect("a source"),
        )
        .and_then(|one| {
            one.coded(
                ExternalIdentifier::new(CodeScheme::new("register-a", Some("S2"))?, "077")?,
                EffectivePeriod::ALWAYS,
            )
        })
        .expect("a revision");
        let register = RegistryBuilder::new("test-2")
            .place(earlier)
            .place(later)
            .build(&mut budget())
            .expect("a register");
        let code = CodeQuery::code("078");
        let ask = |on: &str| TemporalQuery::on(day(on));
        assert_eq!(
            resolve_code(
                &register,
                &code,
                ask("2026-04-02").as_known_on(day("2026-02-28"))
            )
            .expect("an answer"),
            Resolution::Unknown
        );
        assert_eq!(
            resolve_code(&register, &code, ask("2026-03-20"))
                .expect("an answer")
                .outcome(),
            "historical_only"
        );
        assert_eq!(
            resolve_code(&register, &code, ask("2026-04-02"))
                .expect("an answer")
                .outcome(),
            "resolved"
        );
    }
}
