<!-- Conflict simulation; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/fake/conflict_simulation.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Trigger scripted version conflicts before state publication and leave prior contents unchanged. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/fake/conflict_simulation.rs` at line 868.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

The fake backend produces deterministic conflict evidence over the pinned profile without implying production conflict or success. Trigger scripted version conflicts before state publication and leave prior contents unchanged. Qualify the applicable `FixtureId, EffectId, OperationPhase, ScriptRevision` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Scripted datastore conformance fixture
   ↓
Conflict simulation
   ↓
Isolated outcome for a test harness
~~~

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

**Proposed; NotRun.** Archived integration scenario: **Fake  /  NotRun.** Simulate durable apply then lost reply once. A retry recovers the original result and one state effect, but verification records this as a simulation, not as provider durability. Isolated module check: Two synthetic expected revisions both target V2; one advances to V3 and the other retains an explicit stale conflict, not another write.
