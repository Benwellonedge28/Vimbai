# Ownership

This file owns the planned `src/backends/neo4j/mod.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Keep deprecated deployment behavior out of provider routing; retain approved extraction capability and recorded source provenance.

No Rust source exists at this planned path in the verified revision.

[choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) describes Neo4j as a migration source rather than a deployment fallback. [neo4j_client.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/neo4j_client.rs) retains explicit legacy connection support.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:817](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L817).

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Keep deprecated deployment behavior out of provider routing; retain approved extraction capability and recorded source provenance. Qualify the applicable `SourceGraphId, ReadCut, EdgeKey, MigrationRevision` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

**File-specific invariant:** Expose exactly these owner-local direct contracts: legacy_backend.rs, connection.rs, configuration.rs, legacy_schema.rs, cypher_binding.rs, parameter_binding.rs, legacy_record_reader.rs, legacy_relationship_reader.rs, legacy_export.rs, migration_source.rs, compatibility.rs, diagnostics.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `compatibility.rs.md`, `configuration.rs.md`, `connection.rs.md`, `cypher_binding.rs.md`, `diagnostics.rs.md`, `legacy_backend.rs.md`, `legacy_export.rs.md`, `legacy_record_reader.rs.md`, `legacy_relationship_reader.rs.md`, `legacy_schema.rs.md`, `migration_source.rs.md`, `parameter_binding.rs.md`.

# Integration

```text
Authorized legacy graph extraction scope
   ↓
Database adapter backends/neo4j/mod
   ↓
Qualified legacy extraction and target validator
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `CutUnavailable, OrphanEndpoint or ProviderRoleDenied` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `SourceGraphId, ReadCut, EdgeKey, MigrationRevision`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

Run [DB109-04](../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-04) and module-specific checks for this rule: Keep deprecated deployment behavior out of provider routing; retain approved extraction capability and recorded source provenance. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/backends/neo4j declares all 12 direct contracts except diagnostics.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-04`. This is design qualification only; execution and owner acceptance remain NotRun.
