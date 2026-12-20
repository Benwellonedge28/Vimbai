<!-- Src Resources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compute_budget.rs`, `concurrency_budget.rs`, `energy_profile.rs`, `memory_budget.rs`, `resource_evidence.rs`, `resource_profile.rs`, `storage_budget.rs`. The pinned owner design declares `src/resources/mod.rs` at line 2381.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Expose mapped local interfaces: `backpressure.rs`, `compute_budget.rs`, `concurrency_budget.rs`, `energy_profile.rs`, `execution_budget.rs`, `memory_budget.rs`, `network_budget.rs`, `resource_admission.rs`, `resource_evidence.rs`, `resource_exhaustion.rs`, `resource_profile.rs`, `storage_budget.rs`. Importing a module is inert and gives no execution authority. Verify the declared composition of these previously qualified child contracts: `compute_budget.rs`, `concurrency_budget.rs`, `energy_profile.rs`, `memory_budget.rs`, `resource_evidence.rs`, `resource_profile.rs`, `storage_budget.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped request and independent durable outcomes
   ↓
Src Resources interface composition
   ↓
bounded automation recovery and evidence
~~~

# Scalability

No semantic limit is imposed on eligible resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After committing a synthetic local effect, lose the reply. Reconcile original ID, then record outcome without repeating. Stale writer/fence cannot do work after replacement. For this module, compare closure over `compute_budget.rs`, `concurrency_budget.rs`, `energy_profile.rs`, `memory_budget.rs`, `resource_evidence.rs`, `resource_profile.rs`, `storage_budget.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
