# Ownership

This file owns the planned `src/backends/mod.rs` responsibility in the [Database design](../../DATABASE-DESIGN.md). Dispatch admitted storage roles to explicit providers; hosted PostgreSQL cannot silently become local SQLite, file, fake or a retired Neo4j migration source.

No Rust source exists at this planned path in the verified revision.

[choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) selects PostgreSQL as the configured deployment provider without implicit fallback to another backend.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:473](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L473).

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Dispatch admitted storage roles to explicit providers; hosted PostgreSQL cannot silently become local SQLite, file, fake or a retired Neo4j migration source. Qualify the applicable `StorageMode, ProviderId, ConfigurationEpoch, CapabilityRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

**File-specific invariant:** Expose exactly these owner-local direct contracts: backend.rs, backend_registry.rs, backend_factory.rs, backend_capabilities.rs, backend_lifecycle.rs, backend_validation.rs, sqlite/mod.rs, postgres/mod.rs, neo4j/mod.rs, file/mod.rs, fake/mod.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `backend.rs.md`, `backend_capabilities.rs.md`, `backend_factory.rs.md`, `backend_lifecycle.rs.md`, `backend_registry.rs.md`, `backend_validation.rs.md`, `fake/mod.rs.md`, `file/mod.rs.md`, `neo4j/mod.rs.md`, `postgres/mod.rs.md`, `sqlite/mod.rs.md`.

# Integration

```text
Approved runtime provider selection
   ↓
Database adapter backends/mod
   ↓
Qualified provider binding or refused readiness
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `MissingConfiguration, ProviderMismatch or CapabilityUnverified` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `StorageMode, ProviderId, ConfigurationEpoch, CapabilityRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

Run [DB109-01](../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-01) and module-specific checks for this rule: Dispatch admitted storage roles to explicit providers; hosted PostgreSQL cannot silently become local SQLite, file, fake or a retired Neo4j migration source. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/backends declares all 11 direct contracts except fake/mod.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-01`. This is design qualification only; execution and owner acceptance remain NotRun.
