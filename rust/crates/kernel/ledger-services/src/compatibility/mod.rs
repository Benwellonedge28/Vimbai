//! The older service shapes, kept readable behind their own names: the control account service, the integrity service, the document
//! state machine, the double-entry helper, lookup by name. Reading them never gives them the standing of the newer checks.

pub mod deprecation;
pub mod legacy_account_types;
pub mod legacy_accounts;
pub mod legacy_control_accounts;
pub mod legacy_double_entry;
pub mod legacy_error_types;
pub mod legacy_integrity;
pub mod legacy_name_resolution;
pub mod legacy_responses;
pub mod legacy_state_machine;
pub mod legacy_templates;
pub mod legacy_tolerances;
pub mod migration_requirements;
pub mod verification;
pub mod version_negotiation;
