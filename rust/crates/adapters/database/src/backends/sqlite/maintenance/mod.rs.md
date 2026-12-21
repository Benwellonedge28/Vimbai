# Ownership

This file owns the planned `src/backends/sqlite/maintenance/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Coordinate authorized read checks and disruptive maintenance with separate admission and verified outcome.

No Rust source exists at this planned path in the verified revision.

Exact planned placement: [pinned master](../../../../DATABASE-DESIGN.md) at source line 579; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Coordinate authorized read checks and disruptive maintenance with separate admission and verified outcome. Qualify the applicable `StoreGeneration, BookScope, SchemaRevision, OperationRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: Maintenance status must not silently assert data consistency without a recorded check. Direct child contracts: `index_maintenance.rs`, `integrity_check.rs`, `maintenance_policy.rs`, `statistics.rs`, `vacuum.rs`.

# Integration

```text
Approved local SQLite path and schema profile
   ↓
Database adapter backends/sqlite/maintenance/mod
   ↓
Qualified local persistence or read result
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `WrongGeneration, RevisionConflict or UnverifiedCapability` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `StoreGeneration, BookScope, SchemaRevision, OperationRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

File-specific proposed acceptance (NotRun): Job L3 completed with missing consistency result; expect completion observed and consistency unknown.

Run [DB109-10](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-10) and module-specific checks for this rule: Coordinate authorized read checks and disruptive maintenance with separate admission and verified outcome. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
