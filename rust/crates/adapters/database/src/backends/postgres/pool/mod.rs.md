# Ownership

This file owns the planned `src/backends/postgres/pool/mod.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Deliver explicit wait/admit/use/drain stages without making an idle capacity setting into an active concurrency guarantee.

No Rust source exists at this planned path in the verified revision.

Exact planned placement: [pinned master](../../../../DATABASE-DESIGN.md) at source line 669; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Deliver explicit wait/admit/use/drain stages without making an idle capacity setting into an active concurrency guarantee. Qualify the applicable `LeaseId, ProviderEpoch, CapacityRevision, RequestStage` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: Pool availability observations do not imply confirmed database session ownership. Direct child contracts: `connection_checkout.rs`, `connection_pool.rs`, `connection_replacement.rs`, `connection_return.rs`, `connection_validation.rs`, `pool_configuration.rs`, `pool_metrics.rs`, `pool_timeout.rs`.

# Integration

```text
Qualified bounded PostgreSQL admission
   ↓
Database adapter backends/postgres/pool/mod
   ↓
Leased client or bounded wait outcome
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `StaleLease, CapacityUnavailable or Timeout` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `LeaseId, ProviderEpoch, CapacityRevision, RequestStage`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

File-specific proposed acceptance (NotRun): With one available slot and two queued requests, expect one slot assigned and the other waiting.

Run [DB109-07](../../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-07) and module-specific checks for this rule: Deliver explicit wait/admit/use/drain stages without making an idle capacity setting into an active concurrency guarantee. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
