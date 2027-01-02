//! The components a Book type is built from (ledger, invoices, budgets, payroll), each with a descriptor, a schema
//! version and the components it needs. A component registered here is a claim about the engine; whether its data is
//! present in a given Book or archive is checked separately.

use crate::contracts::{Binding, Stage};

pub mod availability;
pub mod compatibility;
pub mod dependencies;
pub mod descriptor;
pub mod inventory;
pub mod registry;
pub mod schema_versions;

/// A Book's record that it uses a component at a schema version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRecord {
    pub binding: Binding,
    pub component: String,
    pub schema_version: u32,
    pub stage: Stage,
    pub verified: bool,
}

impl ComponentRecord {
    pub fn in_effect(&self, asked: &Binding) -> bool {
        self.binding == *asked && self.stage == Stage::Applied && self.verified
    }
}

#[cfg(test)]
pub(crate) fn record(component: &str, schema_version: u32, stage: Stage) -> ComponentRecord {
    use crate::foundation::identity::BookId;
    ComponentRecord {
        binding: Binding::new(&BookId::parse("b").unwrap(), 1),
        component: component.into(),
        schema_version,
        stage,
        verified: true,
    }
}
pub mod document_component;
