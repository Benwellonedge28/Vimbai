//! Writing a register down, with every digit and every day.

use vimbai_common::temporal::CivilDate;

use super::canonical_schema::{
    ChangeRow, CurrencyRow, Days, DigitalFormRow, ExchangeRow, IssuerRow, MemberRow, NameRow,
    OtherNameRow, PieceRow, RegisterDocument, SignRow, StepRow, UnionRow, Units, UsageRow,
};
use crate::definition::EffectivePeriod;
use crate::precision::MinorUnits;
use crate::registry::CurrencyRegistry;

fn days(period: EffectivePeriod) -> Days {
    Days {
        first: period.first().map(written),
        last: period.last().map(written),
    }
}

fn written(day: CivilDate) -> String {
    day.to_string()
}

impl From<&CurrencyRegistry> for RegisterDocument {
    fn from(register: &CurrencyRegistry) -> Self {
        let currencies = register.definitions().iter().map(|one| CurrencyRow {
            identity: one.currency().to_string(),
            edition: one.id.edition(),
            code: one.code.to_string(),
            number: one.numeric.map(|number| number.number()),
            name: one.name.clone(),
            class: one.class.as_str().to_owned(),
            divided: match one.minor_units {
                MinorUnits::Decimal(places) => Units::Places(places),
                MinorUnits::Parts(parts) => Units::Parts(parts),
                MinorUnits::NotApplicable => Units::NotApplicable,
                MinorUnits::Unknown => Units::Unknown,
            },
            used: days(one.period),
            source: one.source.to_string(),
        });
        let changes = register.redenominations().iter().map(|one| ChangeRow {
            from: one.from().to_string(),
            to: one.to().to_string(),
            old_units_for_one: one.ratio().old_units().to_every_place(),
            effective: written(one.effective()),
            source: one.source().to_string(),
        });
        let usages = register.own_usages().iter().map(|one| UsageRow {
            place: one.place.to_string(),
            currency: one.currency.to_string(),
            role: one.role.as_str().to_owned(),
            used: days(one.period),
            source: one.source.to_string(),
        });
        let unions = register.unions().iter().map(|one| UnionRow {
            name: one.name().to_owned(),
            currency: one.currency().to_string(),
            members: one
                .members()
                .iter()
                .map(|member| MemberRow {
                    place: member.place.to_string(),
                    member: days(member.period),
                })
                .collect(),
            source: one.source().to_string(),
        });
        let issuers = register.issuances().iter().map(|one| IssuerRow {
            currency: one.currency.to_string(),
            name: one.authority.name().to_owned(),
            kind: one.authority.kind().as_str().to_owned(),
            issues: days(one.period),
            source: one.source.to_string(),
        });
        let pieces = register.denominations().iter().map(|one| PieceRow {
            currency: one.currency.to_string(),
            kind: one.kind.as_str().to_owned(),
            face: one.face.to_every_place(),
            series: one.series.clone(),
            accepted: days(one.accepted),
            last_issued: one.last_issued.map(written),
            source: one.source.to_string(),
        });
        let steps = register.cash_increments().iter().map(|one| StepRow {
            currency: one.currency.to_string(),
            place: one.place.to_string(),
            step: one.step.to_every_place(),
            used: days(one.period),
            source: one.source.to_string(),
        });
        let exchanges = register.redemptions().iter().map(|one| ExchangeRow {
            currency: one.currency.to_string(),
            at: one.at.clone(),
            first: written(one.first),
            last: one.last.map(written),
            source: one.source.to_string(),
        });
        let signs = register.symbols().iter().map(|one| SignRow {
            currency: one.currency.to_string(),
            sign: one.symbol.clone(),
            short: one.narrow.clone(),
        });
        let names = register.localised_names().iter().map(|one| NameRow {
            currency: one.currency.to_string(),
            language: one.language.to_string(),
            one: one.one.clone(),
            many: one.many.clone(),
        });
        let other_names = register.alternative_names().iter().map(|one| OtherNameRow {
            currency: one.currency.to_string(),
            name: one.name.clone(),
        });
        let digital_forms = register.digital_forms().iter().map(|one| DigitalFormRow {
            currency: one.currency.to_string(),
            name: one.name.clone(),
            place: one.place.to_string(),
            first: one.first.map(written),
            source: one.source.to_string(),
        });
        Self {
            currencies: currencies.collect(),
            changes: changes.collect(),
            usages: usages.collect(),
            unions: unions.collect(),
            issuers: issuers.collect(),
            notes_and_coins: pieces.collect(),
            cash_steps: steps.collect(),
            exchanges: exchanges.collect(),
            signs: signs.collect(),
            names: names.collect(),
            other_names: other_names.collect(),
            digital_forms: digital_forms.collect(),
        }
    }
}
