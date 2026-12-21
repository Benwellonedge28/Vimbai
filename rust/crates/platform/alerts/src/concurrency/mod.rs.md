<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `evaluation_idempotency.rs`, `expected_version.rs`, `lifecycle_transition_guard.rs`, `observation_idempotency.rs`, `rule_revision_guard.rs`, `transition_idempotency.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 1666.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. Expose the mapped local interfaces: `action_idempotency.rs`, `assignment_guard.rs`, `concurrency_verification.rs`, `conflict_resolution.rs`, `conflicting_request.rs`, `cooldown_guard.rs`, `escalation_guard.rs`, `escalation_idempotency.rs`, `evaluation_claim.rs`, `evaluation_idempotency.rs`, `expected_version.rs`, `fencing_binding.rs`, `generation_idempotency.rs`, `idempotency_key.rs`, `idempotency_verification.rs`, `lifecycle_transition_guard.rs`, `observation_idempotency.rs`, `occurrence_commit_guard.rs`, `rule_revision_guard.rs`, `transition_idempotency.rs`, `trigger_counter_guard.rs`. Importing does not call a provider, dispatch delivery or apply effects. Keep the previously verified interfaces `evaluation_idempotency.rs`, `expected_version.rs`, `lifecycle_transition_guard.rs`, `observation_idempotency.rs`, `rule_revision_guard.rs`, `transition_idempotency.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Src Concurrency composition boundary
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline restart repeats the same threshold event and suppresses another notification; one occurrence remains and both delivery attempts are traceable. Exercise the composition with the verified neighboring interfaces `evaluation_idempotency.rs`, `expected_version.rs`, `lifecycle_transition_guard.rs`, `observation_idempotency.rs`, `rule_revision_guard.rs`, `transition_idempotency.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
