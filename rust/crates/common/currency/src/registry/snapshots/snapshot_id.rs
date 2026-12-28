//! The digest of everything a register holds.

use std::fmt;

use vimbai_common::cryptography::hashing::sha256;

use crate::registry::CurrencyRegistry;

/// The same currencies and changes always give the same identity. Any difference gives another.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct RegistrySnapshotId(String);

impl RegistrySnapshotId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RegistrySnapshotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Every list has to be in order already. Neither the indexes nor an earlier identity are part of it.
pub(in crate::registry) fn digest_of(registry: &CurrencyRegistry) -> RegistrySnapshotId {
    let CurrencyRegistry {
        definitions,
        changes,
        usages,
        unions,
        issuances,
        denominations,
        cash_increments,
        redemptions,
        symbols,
        localised_names,
        alternative_names,
        digital_forms,
        by_id: _,
        by_code: _,
        snapshot: _,
    } = registry;
    let mut out = Vec::new();
    // each part is written after its length, so no two lists of parts give the same bytes
    let mut write = |part: &str| {
        out.extend_from_slice(&(part.len() as u64).to_be_bytes());
        out.extend_from_slice(part.as_bytes());
    };
    let day = |day: Option<vimbai_common::temporal::CivilDate>| {
        day.map_or_else(|| "-".to_owned(), |day| day.day_number().to_string())
    };
    write("currency.registry@4");
    write(&definitions.len().to_string());
    for one in definitions {
        write(&one.id.to_string());
        write(one.code.as_str());
        write(
            &one.numeric
                .map_or_else(|| "-".into(), |code| code.to_string()),
        );
        write(&one.name);
        write(one.class.as_str());
        write(&format!("{:?}", one.minor_units));
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    for one in changes {
        write(&one.from().to_string());
        write(&one.to().to_string());
        write(&one.ratio().old_units().to_every_place());
        write(&day(Some(one.effective())));
        write(one.source().as_str());
    }
    for one in usages {
        write("usage");
        write(one.place.as_str());
        write(&one.currency.to_string());
        write(one.role.as_str());
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    for one in unions {
        write("union");
        write(one.name());
        write(&one.currency().to_string());
        write(one.source().as_str());
        for member in one.members() {
            write(member.place.as_str());
            write(&day(member.period.first()));
            write(&day(member.period.last()));
        }
    }
    for one in issuances {
        write("issuer");
        write(&one.currency.to_string());
        write(one.authority.name());
        write(one.authority.kind().as_str());
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    for one in denominations {
        write("denomination");
        write(&one.to_string());
        write(&day(one.accepted.first()));
        write(&day(one.accepted.last()));
        write(&day(one.last_issued));
        write(one.source.as_str());
    }
    for one in cash_increments {
        write("cash");
        write(&one.currency.to_string());
        write(one.place.as_str());
        write(&one.step.to_every_place());
        write(&day(one.period.first()));
        write(&day(one.period.last()));
        write(one.source.as_str());
    }
    for one in redemptions {
        write("exchange");
        write(&one.currency.to_string());
        write(&one.at);
        write(&day(Some(one.first)));
        write(&day(one.last));
        write(one.source.as_str());
    }
    for one in symbols {
        write("symbol");
        write(&one.currency.to_string());
        write(&one.symbol);
        write(&one.narrow);
    }
    for one in localised_names {
        write("name");
        write(&one.currency.to_string());
        write(one.language.as_str());
        write(&one.one);
        write(&one.many);
    }
    for one in alternative_names {
        write("other name");
        write(&one.currency.to_string());
        write(&one.name);
    }
    for one in digital_forms {
        write("digital form");
        write(&one.currency.to_string());
        write(&one.name);
        write(one.place.as_str());
        write(&day(one.first));
        write(one.source.as_str());
    }
    RegistrySnapshotId(sha256(&out).hex())
}
