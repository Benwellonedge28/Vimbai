# Ownership

This file owns the planned `src/backends/neo4j/parameter_binding.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Bind validated data values using the provider parameter API; only registered template supplies identifier and query structure.

No Rust source exists at this planned path in the verified revision.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:823](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L823).

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Bind validated data values using the provider parameter API; only registered template supplies identifier and query structure. Qualify the applicable `SourceGraphId, ReadCut, EdgeKey, MigrationRevision` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

**File-specific invariant:** Legacy graph-extraction contract records declared template reference and typed value metadata separately; a fixture value cannot select a template or indicate successful extraction.

# Integration

```text
Authorized legacy graph extraction scope
   ↓
Database adapter backends/neo4j/parameter_binding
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

Run [DB109-04](../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-04) and module-specific checks for this rule: Bind validated data values using the provider parameter API; only registered template supplies identifier and query structure. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** An inert migration descriptor includes a value label but no registered template reference. Report unresolved qualification and no graph extraction, query or provider contact.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-04`. This is design qualification only; execution and owner acceptance remain NotRun.
