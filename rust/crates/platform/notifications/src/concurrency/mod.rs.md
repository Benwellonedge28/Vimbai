<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `concurrency_verification.rs`, `conflict_resolution.rs`, `expected_version.rs`, `expiration_guard.rs`, `preference_revision_guard.rs`, `read_transition_guard.rs`, `recipient_copy_guard.rs`, `template_revision_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2201.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Expose only declared child interfaces: `cancellation_guard.rs`, `concurrency_verification.rs`, `conflict_resolution.rs`, `delivery_attempt_guard.rs`, `delivery_claim.rs`, `expected_version.rs`, `expiration_guard.rs`, `fanout_guard.rs`, `fencing_binding.rs`, `notification_commit_guard.rs`, `preference_revision_guard.rs`, `read_transition_guard.rs`, `recipient_copy_guard.rs`, `template_revision_guard.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `concurrency_verification.rs`, `conflict_resolution.rs`, `expected_version.rs`, `expiration_guard.rs`, `preference_revision_guard.rs`, `read_transition_guard.rs`, `recipient_copy_guard.rs`, `template_revision_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified event owners and current fenced delivery workers
   ↓
Src Concurrency composition boundary
   ↓
bounded notice generation and independent operational views
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One fixture event enters twice; one scoped intent is recorded. A cross-scope revoked worker cannot resume the attempt, and partial provider telemetry cannot upgrade an accepted-unconfirmed label. Exercise the composition with the verified neighboring interfaces `concurrency_verification.rs`, `conflict_resolution.rs`, `expected_version.rs`, `expiration_guard.rs`, `preference_revision_guard.rs`, `read_transition_guard.rs`, `recipient_copy_guard.rs`, `template_revision_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
