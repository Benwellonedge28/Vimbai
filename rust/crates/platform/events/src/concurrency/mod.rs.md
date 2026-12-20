<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `checkpoint_commit_guard.rs`, `concurrency_verification.rs`, `conflict_classification.rs`, `delivery_claim_guard.rs`, `expected_version.rs`, `fencing_binding.rs`, `publication_identity_guard.rs`, `replay_guard.rs`, `retention_guard.rs`, `sequence_assignment_guard.rs`, `stream_append_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 1943.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Expose only declared child interfaces: `acknowledgement_guard.rs`, `checkpoint_commit_guard.rs`, `concurrency_verification.rs`, `conflict_classification.rs`, `consumer_group_guard.rs`, `delivery_claim_guard.rs`, `expected_version.rs`, `fencing_binding.rs`, `publication_identity_guard.rs`, `replay_guard.rs`, `retention_guard.rs`, `sequence_assignment_guard.rs`, `stream_append_guard.rs`, `subscription_update_guard.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `checkpoint_commit_guard.rs`, `concurrency_verification.rs`, `conflict_classification.rs`, `delivery_claim_guard.rs`, `expected_version.rs`, `fencing_binding.rs`, `publication_identity_guard.rs`, `replay_guard.rs`, `retention_guard.rs`, `sequence_assignment_guard.rs`, `stream_append_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Src Concurrency composition boundary
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Cancel after durable dispatch intent but before receiving an attempt result. Resume only under the current writer fence and original identity; disallow duplicate sends and report unverifiable delivery as unknown. Exercise the composition with the verified neighboring interfaces `checkpoint_commit_guard.rs`, `concurrency_verification.rs`, `conflict_classification.rs`, `delivery_claim_guard.rs`, `expected_version.rs`, `fencing_binding.rs`, `publication_identity_guard.rs`, `replay_guard.rs`, `retention_guard.rs`, `sequence_assignment_guard.rs`, `stream_append_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
