<!-- Src Portability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `configuration_export.rs`, `configuration_import.rs`, `deployment_migration.rs`, `external_reference_export.rs`, `mapping_export.rs`, `mapping_import.rs`. The pinned owner design declares `src/portability/mod.rs` at line 2174.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. Expose the mapped local interfaces: `compatibility_validation.rs`, `configuration_export.rs`, `configuration_import.rs`, `deployment_migration.rs`, `external_reference_export.rs`, `integration_package.rs`, `mapping_export.rs`, `mapping_import.rs`, `provider_replacement.rs`. Importing does not call a provider, dispatch delivery or apply effects. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `configuration_export.rs`, `configuration_import.rs`, `deployment_migration.rs`, `external_reference_export.rs`, `mapping_export.rs`, `mapping_import.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped transfer cursor and durable checkpoint
   ↓
Src Portability interface composition
   ↓
same-scope resume and migration review
~~~

# Scalability

No semantic limit is imposed on eligible portability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A stream loses its reply after page two. Resume at the next unconfirmed range using original identity; repeated page two adds no records, and switched Book scope is rejected. For this module, compare closure over `compatibility_validation.rs`, `configuration_export.rs`, `configuration_import.rs`, `deployment_migration.rs`, `external_reference_export.rs`, `mapping_export.rs`, `mapping_import.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
