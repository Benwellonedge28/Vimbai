# Ownership

This file owns the planned `src/backends/sqlite/records/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Provide scoped and parameterized record operations without using a connection-global default Book.

No Rust source exists at this planned path in the verified revision.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:538](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L538).

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Provide scoped and parameterized record operations without using a connection-global default Book. Qualify the applicable `StoreGeneration, BookScope, SchemaRevision, OperationRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

**File-specific invariant:** Expose exactly these owner-local direct contracts: insert.rs, update.rs, conditional_update.rs, read.rs, delete.rs, batch.rs, pagination.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `batch.rs.md`, `conditional_update.rs.md`, `delete.rs.md`, `insert.rs.md`, `pagination.rs.md`, `read.rs.md`, `update.rs.md`.

# Integration

```text
Approved local SQLite path and schema profile
   ↓
Database adapter backends/sqlite/records/mod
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

Run [DB109-10](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-10) and module-specific checks for this rule: Provide scoped and parameterized record operations without using a connection-global default Book. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/backends/sqlite/records declares all 7 direct contracts except pagination.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-10`. This is design qualification only; execution and owner acceptance remain NotRun.
