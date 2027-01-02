<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `checkpoints.rs`, `component_migration.rs`, `mapping.rs`, `reconciliation.rs`, `report.rs`, `request.rs`, `rollback.rs`, `schema_migration.rs`, `source_inventory.rs`, `validation.rs`, `version_migration.rs`. The pinned owner design declares `src/migration/mod.rs` at line 1366.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Expose only these mapped local interfaces: `checkpoints.rs`, `component_migration.rs`, `mapping.rs`, `reconciliation.rs`, `report.rs`, `request.rs`, `rollback.rs`, `schema_migration.rs`, `source_inventory.rs`, `validation.rs`, `version_migration.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `checkpoints.rs`, `component_migration.rs`, `mapping.rs`, `reconciliation.rs`, `report.rs`, `request.rs`, `rollback.rs`, `schema_migration.rs`, `source_inventory.rs`, `validation.rs`, `version_migration.rs`. Importing the group dispatches no work.

# Integration

~~~text
pinned legacy records and module verification fixtures
   ↓
Src Migration module boundary
   ↓
cutover and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal Book counts but crossed owner IDs fail cutover; test all six launch profiles and unmapped legacy tiers without deleting historical records. In a synthetic composition fixture, import each previously qualified child (`checkpoints.rs`, `component_migration.rs`, `mapping.rs`, `reconciliation.rs`, `report.rs`, `request.rs`, `rollback.rs`, `schema_migration.rs`, `source_inventory.rs`, `validation.rs`, `version_migration.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

## As built, 2027-01-02

Built in `mod.rs`.
