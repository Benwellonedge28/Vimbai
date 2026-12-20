<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `compatibility_validation.rs`, `embedded_datasets.rs`, `historical_preservation.rs`, `identifier_migration.rs`, `legacy_catalogues.rs`, `migration_plan.rs`, `reconciliation.rs`, `release_migration.rs`, `schema_migration.rs`. The pinned owner design declares `src/migration/mod.rs` at line 1886.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. Expose the mapped local interfaces: `compatibility_validation.rs`, `embedded_datasets.rs`, `historical_preservation.rs`, `identifier_migration.rs`, `legacy_catalogues.rs`, `migration_plan.rs`, `reconciliation.rs`, `release_migration.rs`, `schema_migration.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `compatibility_validation.rs`, `embedded_datasets.rs`, `historical_preservation.rs`, `identifier_migration.rs`, `legacy_catalogues.rs`, `migration_plan.rs`, `reconciliation.rs`, `release_migration.rs`, `schema_migration.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified versioned records and durable checkpoints
   ↓
Src Migration module boundary
   ↓
repository cutover and replay owners
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two editions have the right counts but an alias changed owner. Block cutover; resolve a lost activation receipt through original operation lookup. In a synthetic composition fixture, import each previously qualified child (`compatibility_validation.rs`, `embedded_datasets.rs`, `historical_preservation.rs`, `identifier_migration.rs`, `legacy_catalogues.rs`, `migration_plan.rs`, `reconciliation.rs`, `release_migration.rs`, `schema_migration.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
