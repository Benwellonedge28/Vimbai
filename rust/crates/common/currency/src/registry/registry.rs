//! The register.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::{RegistryBuilder, RegistrySnapshotId};
use crate::definition::CurrencyDefinition;
use crate::denomination::{every_denomination, Denomination};
use crate::digital::{every_digital_form, DigitalForm};
use crate::identity::{AlphabeticCode, CurrencyId};
use crate::issuing_authorities::{every_issuance, Issuance};
use crate::jurisdiction::{areas::every_usage, CurrencyUsage};
use crate::localisation::{
    every_alternative_name, every_localised_name, every_symbol, AlternativeName, CurrencySymbol,
    LocalisedName,
};
use crate::monetary_unions::{every_union, MonetaryUnion};
use crate::precision::{every_cash_increment, CashIncrement};
use crate::redenomination::{every_redemption, RedemptionTerms, Redenomination};
use crate::standards::iso_4217;
use crate::CurrencyError;

/// Every currency of one snapshot. It cannot change; an addition makes another register with another snapshot identity.
#[derive(Clone, Debug)]
pub struct CurrencyRegistry {
    pub(super) definitions: Vec<CurrencyDefinition>,
    pub(super) changes: Vec<Redenomination>,
    pub(super) usages: Vec<CurrencyUsage>,
    pub(super) unions: Vec<MonetaryUnion>,
    pub(super) issuances: Vec<Issuance>,
    pub(super) denominations: Vec<Denomination>,
    pub(super) cash_increments: Vec<CashIncrement>,
    pub(super) redemptions: Vec<RedemptionTerms>,
    pub(super) symbols: Vec<CurrencySymbol>,
    pub(super) localised_names: Vec<LocalisedName>,
    pub(super) alternative_names: Vec<AlternativeName>,
    pub(super) digital_forms: Vec<DigitalForm>,
    pub(super) by_id: BTreeMap<CurrencyId, usize>,
    pub(super) by_code: BTreeMap<AlphabeticCode, Vec<usize>>,
    pub(super) snapshot: RegistrySnapshotId,
}

impl CurrencyRegistry {
    /// In the order of their identities.
    pub fn definitions(&self) -> &[CurrencyDefinition] {
        &self.definitions
    }

    pub fn redenominations(&self) -> &[Redenomination] {
        &self.changes
    }

    /// Uses recorded for a place itself. Those that follow from a union are in [`usages`](Self::usages) as well.
    pub fn own_usages(&self) -> &[CurrencyUsage] {
        &self.usages
    }

    pub fn unions(&self) -> &[MonetaryUnion] {
        &self.unions
    }

    pub fn issuances(&self) -> &[Issuance] {
        &self.issuances
    }

    pub fn denominations(&self) -> &[Denomination] {
        &self.denominations
    }

    pub fn cash_increments(&self) -> &[CashIncrement] {
        &self.cash_increments
    }

    pub fn redemptions(&self) -> &[RedemptionTerms] {
        &self.redemptions
    }

    pub fn symbols(&self) -> &[CurrencySymbol] {
        &self.symbols
    }

    pub fn localised_names(&self) -> &[LocalisedName] {
        &self.localised_names
    }

    pub fn alternative_names(&self) -> &[AlternativeName] {
        &self.alternative_names
    }

    pub fn digital_forms(&self) -> &[DigitalForm] {
        &self.digital_forms
    }

    pub fn snapshot_id(&self) -> &RegistrySnapshotId {
        &self.snapshot
    }

    pub fn by_identity(&self, id: &CurrencyId) -> Option<&CurrencyDefinition> {
        self.by_id.get(id).map(|&at| &self.definitions[at])
    }
}

/// The register that comes with the program. It needs no network and no file.
pub fn bundled() -> &'static CurrencyRegistry {
    static BUNDLED: OnceLock<CurrencyRegistry> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        put_together().expect("the currencies that come with the program agree with each other")
    })
}

fn put_together() -> Result<CurrencyRegistry, CurrencyError> {
    let (definitions, changes) = iso_4217::every_currency()?;
    let mut builder = RegistryBuilder::new();
    for one in definitions {
        builder = builder.currency(one);
    }
    for one in changes {
        builder = builder.change(one);
    }
    for one in every_usage()? {
        builder = builder.usage(one);
    }
    for one in every_union()? {
        builder = builder.union(one);
    }
    for one in every_issuance()? {
        builder = builder.issuance(one);
    }
    for one in every_denomination()? {
        builder = builder.denomination(one);
    }
    for one in every_cash_increment()? {
        builder = builder.cash_step(one);
    }
    for one in every_redemption()? {
        builder = builder.redemption(one);
    }
    for one in every_symbol()? {
        builder = builder.symbol(one);
    }
    for one in every_localised_name()? {
        builder = builder.localised_name(one);
    }
    for one in every_alternative_name()? {
        builder = builder.alternative_name(one);
    }
    for one in every_digital_form()? {
        builder = builder.digital_form(one);
    }
    builder.build()
}
