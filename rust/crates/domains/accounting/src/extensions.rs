//! Approved provider ports. A provider (a framework, a rule set, a report layout) plugs in through one of these ports
//! after Accounting has approved its revision for the scopes it may serve. A provider is never arbitrary executable
//! code, never writes to a journal, and never skips Accounting's own review: its answers are inputs that Accounting
//! checks and turns into its own decisions.

pub mod accounting_rule;
pub mod accounting_treatment;
pub mod capability_negotiation;
pub mod compatibility;
pub mod framework_provider;
pub mod registry;
pub mod report_definition;
pub mod validation;

/// Which provider, at which approved revision, is asked, for what purpose.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProviderRef {
    pub provider: String,
    pub revision: String,
    pub purpose: String,
}

/// A provider's answer as Accounting sees it: what it qualified, and what it left unresolved, kept apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderAnswer<T> {
    pub from: ProviderRef,
    pub qualified: Option<T>,
    pub unresolved: Vec<String>,
}
