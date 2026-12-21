# Ownership

This file owns the planned `src/backends/postgres/replication_binding/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Consume provider topology evidence without treating connection health or integer positions on different timelines as equivalent.

No Rust source exists at this planned path in the verified revision.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:739](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L739).

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Consume provider topology evidence without treating connection health or integer positions on different timelines as equivalent. Qualify the applicable `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

**File-specific invariant:** Expose exactly these owner-local direct contracts: primary_reference.rs, replica_reference.rs, replication_position.rs, replication_lag.rs, read_consistency.rs, failover_binding.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `failover_binding.rs.md`, `primary_reference.rs.md`, `read_consistency.rs.md`, `replica_reference.rs.md`, `replication_lag.rs.md`, `replication_position.rs.md`.

# Integration

```text
Authorized backup/replica lineage and target evidence
   ↓
Database adapter backends/postgres/replication_binding/mod
   ↓
Isolated recovery or verified authorized read cut
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `IncompleteLineage, UnsafeTarget or CutUnavailable` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

Run [DB109-08](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-08) and module-specific checks for this rule: Consume provider topology evidence without treating connection health or integer positions on different timelines as equivalent. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/backends/postgres/replication_binding declares all 6 direct contracts except failover_binding.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-08`. This is design qualification only; execution and owner acceptance remain NotRun.
