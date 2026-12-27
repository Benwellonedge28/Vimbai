//! Reading a written register. It goes through the same checks as the one that comes with the program.

use vimbai_common::temporal::{read_date, CivilDate};
use vimbai_common::Money;

use super::canonical_schema::{Days, RegisterDocument, Units};
use crate::classification::CurrencyClass;
use crate::definition::{CurrencyDefinition, EffectivePeriod};
use crate::denomination::{Denomination, DenominationKind};
use crate::digital::DigitalForm;
use crate::identity::{AlphabeticCode, CurrencyDefinitionId, CurrencyId, NumericCode};
use crate::issuing_authorities::{AuthorityReference, AuthorityType, Issuance};
use crate::jurisdiction::{CurrencyUsage, JurisdictionReference, UsageRole};
use crate::localisation::{AlternativeName, CurrencySymbol, LanguageReference, LocalisedName};
use crate::monetary_unions::{Membership, MonetaryUnion};
use crate::precision::{CashIncrement, MinorUnits};
use crate::provenance::SourceReference;
use crate::redenomination::{RedemptionTerms, Redenomination, RedenominationRatio};
use crate::registry::{CurrencyRegistry, RegistryBuilder};
use crate::CurrencyError;

fn day(text: &str) -> Result<CivilDate, CurrencyError> {
    read_date(text).map_err(|_| CurrencyError::InvalidEffectivePeriod(format!("{text:?}")))
}

fn maybe_day(text: Option<&String>) -> Result<Option<CivilDate>, CurrencyError> {
    text.map(|text| day(text)).transpose()
}

fn period(days: &Days) -> Result<EffectivePeriod, CurrencyError> {
    EffectivePeriod::new(
        maybe_day(days.first.as_ref())?,
        maybe_day(days.last.as_ref())?,
    )
}

fn figure(text: &str) -> Result<Money, CurrencyError> {
    Money::parse(text).map_err(|_| CurrencyError::InvalidDefinition(format!("the figure {text:?}")))
}

/// The one of `all` that is written with `word`.
fn one_of<T: Copy>(
    all: &[T],
    written: fn(T) -> &'static str,
    word: &str,
) -> Result<T, CurrencyError> {
    all.iter()
        .copied()
        .find(|&one| written(one) == word)
        .ok_or_else(|| CurrencyError::InvalidDefinition(format!("the word {word:?}")))
}

impl TryFrom<&RegisterDocument> for CurrencyRegistry {
    type Error = CurrencyError;

    fn try_from(written: &RegisterDocument) -> Result<Self, CurrencyError> {
        use CurrencyClass as Class;
        let mut builder = RegistryBuilder::new();
        for one in &written.currencies {
            let id = CurrencyDefinitionId::new(CurrencyId::parse(&one.identity)?, one.edition)?;
            let classes = [
                Class::Official,
                Class::Custom,
                Class::Community,
                Class::Digital,
                Class::AccountingUnit,
                Class::PreciousMetal,
                Class::Reserved,
            ];
            builder = builder.currency(CurrencyDefinition {
                id,
                code: AlphabeticCode::read(&one.code)?,
                numeric: one.number.map(NumericCode::new).transpose()?,
                name: one.name.clone(),
                class: one_of(&classes, Class::as_str, &one.class)?,
                minor_units: match one.divided {
                    Units::Places(places) => MinorUnits::Decimal(places),
                    Units::Parts(parts) => MinorUnits::Parts(parts),
                    Units::NotApplicable => MinorUnits::NotApplicable,
                    Units::Unknown => MinorUnits::Unknown,
                },
                period: period(&one.used)?,
                source: SourceReference::new(&one.source)?,
            });
        }
        for one in &written.changes {
            builder = builder.change(Redenomination::new(
                CurrencyId::parse(&one.from)?,
                CurrencyId::parse(&one.to)?,
                RedenominationRatio::old_units_for_one(&one.old_units_for_one)?,
                day(&one.effective)?,
                SourceReference::new(&one.source)?,
            )?);
        }
        for one in &written.usages {
            let roles = [
                UsageRole::Official,
                UsageRole::Union,
                UsageRole::Territorial,
                UsageRole::ForeignOfficial,
                UsageRole::LegalTender,
            ];
            builder = builder.usage(CurrencyUsage {
                place: JurisdictionReference::read(&one.place)?,
                currency: CurrencyId::parse(&one.currency)?,
                role: one_of(&roles, UsageRole::as_str, &one.role)?,
                period: period(&one.used)?,
                source: SourceReference::new(&one.source)?,
            });
        }
        for one in &written.unions {
            let members = one.members.iter().map(|member| {
                Ok(Membership {
                    place: JurisdictionReference::read(&member.place)?,
                    period: period(&member.member)?,
                })
            });
            builder = builder.union(MonetaryUnion::new(
                &one.name,
                CurrencyId::parse(&one.currency)?,
                members.collect::<Result<_, CurrencyError>>()?,
                SourceReference::new(&one.source)?,
            )?);
        }
        for one in &written.issuers {
            let kinds = [
                AuthorityType::CentralBank,
                AuthorityType::MonetaryAuthority,
                AuthorityType::PrivateIssuer,
            ];
            let kind = one_of(&kinds, AuthorityType::as_str, &one.kind)?;
            builder = builder.issuance(Issuance {
                currency: CurrencyId::parse(&one.currency)?,
                authority: AuthorityReference::new(&one.name, kind)?,
                period: period(&one.issues)?,
                source: SourceReference::new(&one.source)?,
            });
        }
        for one in &written.notes_and_coins {
            let kinds = [DenominationKind::Banknote, DenominationKind::Coin];
            builder = builder.denomination(Denomination {
                currency: CurrencyId::parse(&one.currency)?,
                kind: one_of(&kinds, DenominationKind::as_str, &one.kind)?,
                face: figure(&one.face)?,
                series: one.series.clone(),
                accepted: period(&one.accepted)?,
                last_issued: maybe_day(one.last_issued.as_ref())?,
                source: SourceReference::new(&one.source)?,
            });
        }
        for one in &written.cash_steps {
            builder = builder.cash_step(CashIncrement {
                currency: CurrencyId::parse(&one.currency)?,
                place: JurisdictionReference::read(&one.place)?,
                step: figure(&one.step)?,
                period: period(&one.used)?,
                source: SourceReference::new(&one.source)?,
            });
        }
        for one in &written.exchanges {
            builder = builder.redemption(RedemptionTerms {
                currency: CurrencyId::parse(&one.currency)?,
                at: one.at.clone(),
                first: day(&one.first)?,
                last: maybe_day(one.last.as_ref())?,
                source: SourceReference::new(&one.source)?,
            });
        }
        for one in &written.signs {
            builder = builder.symbol(CurrencySymbol {
                currency: CurrencyId::parse(&one.currency)?,
                symbol: one.sign.clone(),
                narrow: one.short.clone(),
            });
        }
        for one in &written.names {
            builder = builder.localised_name(LocalisedName {
                currency: CurrencyId::parse(&one.currency)?,
                language: LanguageReference::read(&one.language)?,
                one: one.one.clone(),
                many: one.many.clone(),
            });
        }
        for one in &written.other_names {
            builder = builder.alternative_name(AlternativeName {
                currency: CurrencyId::parse(&one.currency)?,
                name: one.name.clone(),
            });
        }
        for one in &written.digital_forms {
            builder = builder.digital_form(DigitalForm {
                currency: CurrencyId::parse(&one.currency)?,
                name: one.name.clone(),
                place: JurisdictionReference::read(&one.place)?,
                first: maybe_day(one.first.as_ref())?,
                source: SourceReference::new(&one.source)?,
            });
        }
        builder.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn a_register_written_and_read_again_is_the_same_register() {
        let written = RegisterDocument::from(bundled());
        let text = serde_json::to_string(&written).expect("text");
        let read: RegisterDocument = serde_json::from_str(&text).expect("a document");
        let again = CurrencyRegistry::try_from(&read).expect("a register");
        assert_eq!(again.snapshot_id(), bundled().snapshot_id());
        assert_eq!(again.definitions(), bundled().definitions());
    }

    #[test]
    fn what_is_not_understood_is_refused() {
        let text = serde_json::to_string(&RegisterDocument::from(bundled())).expect("text");
        let register = |text: &str| {
            let read: RegisterDocument = serde_json::from_str(text).map_err(|_| ())?;
            CurrencyRegistry::try_from(&read).map_err(|_| ())
        };
        for (from, to) in [
            (r#""class":"official""#, r#""class":"imaginary""#),
            (
                r#""class":"official""#,
                r#""class":"official","taxed":true"#,
            ),
            (r#""edition":1"#, r#""edition":0"#),
            (r#""face":"100.00""#, r#""face":"1e""#),
            (r#""effective":"2"#, r#""effective":"x2"#),
        ] {
            assert!(text.contains(from), "{from}");
            assert!(register(&text.replacen(from, to, 1)).is_err(), "{to}");
        }
    }
}
