# Ownership

This file owns the planned `src/backends/fake/mod.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Expose deterministic test fakes without qualifying real storage, server credentials or hosted behavior.

No Rust source exists at this planned path in the verified revision.

[fake.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/fake.rs) exposes scripted FakeGraph responses and separate MemoryGraph state. These can test control flow but cannot establish external provider durability.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 862; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Expose deterministic test fakes without qualifying real storage, server credentials or hosted behavior. Qualify the applicable `FixtureId, EffectId, OperationPhase, ScriptRevision` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: A fake provider response must advertise its test-only provenance and never qualify a production guarantee. Direct child contracts: `conflict_simulation.rs`, `conformance_binding.rs`, `deterministic_state.rs`, `failure_simulation.rs`, `fake_backend.rs`, `operation_recorder.rs`, `recovery_simulation.rs`, `scripted_response.rs`, `transaction_simulation.rs`.

# Integration

```text
Scripted datastore conformance fixture
   ↓
Database adapter backends/fake/mod
   ↓
Isolated outcome for a test harness
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `UnexpectedCall, ScriptMismatch or UnsupportedProfile` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `FixtureId, EffectId, OperationPhase, ScriptRevision`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

File-specific proposed acceptance (NotRun): Request real durability evidence using fake result F1; expect test-only provenance, not a successful durable receipt.

Run [DB109-02](../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-02) and module-specific checks for this rule: Expose deterministic test fakes without qualifying real storage, server credentials or hosted behavior. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
