//! Describing a Book for moving it elsewhere: manifests of its accounts, entries, history, links and evidence by stable id, and the
//! checks that a copy holds the same things. Nothing here exports or imports; it describes and compares.

pub mod account_manifest;
pub mod evidence_manifest;
pub mod export_completeness;
pub mod export_reader;
pub mod financial_manifest;
pub mod history_manifest;
pub mod identity_preservation;
pub mod import_inspection;
pub mod journal_manifest;
pub mod migration_equivalence;
pub mod portable_reference;
pub mod relationship_manifest;
pub mod snapshot_manifest;
pub mod source_destination_comparison;
pub mod verification_report;

pub use financial_manifest::FinancialManifest;
