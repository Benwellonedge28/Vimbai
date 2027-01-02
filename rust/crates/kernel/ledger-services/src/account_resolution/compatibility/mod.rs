//! The older way of finding accounts, by name in a chart without roles, kept for the Books that still need it and kept apart from the
//! qualified path: what it finds is labelled as found by name, and it retires only for a Book whose accounts have all been given roles.

pub mod deprecation;
pub mod legacy_name_lookup;
pub mod legacy_role_mapping;
pub mod migration_evidence;
