<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `failure_classification.rs`, `observation_unavailable.rs`, `recovery_context.rs`, `uncertain_action_reconciliation.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 1851.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. Expose the mapped local interfaces: `bulkhead_binding.rs`, `checkpoint_recovery.rs`, `circuit_breaker_binding.rs`, `degraded_evaluation.rs`, `dependency_health_binding.rs`, `expired_evaluation_claim.rs`, `failure_classification.rs`, `incomplete_alert_generation.rs`, `inconsistent_trigger_counter.rs`, `interrupted_evaluation.rs`, `local_continuity.rs`, `missed_deadline_recovery.rs`, `missed_escalation_recovery.rs`, `notification_unavailable.rs`, `observation_unavailable.rs`, `pending_action_recovery.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `resilience_verification.rs`, `retry_policy_binding.rs`, `uncertain_action_reconciliation.rs`. Importing does not call a provider, dispatch delivery or apply effects. Keep the previously verified interfaces `failure_classification.rs`, `observation_unavailable.rs`, `recovery_context.rs`, `uncertain_action_reconciliation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Src Resilience composition boundary
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline restart repeats the same threshold event and suppresses another notification; one occurrence remains and both delivery attempts are traceable. Exercise the composition with the verified neighboring interfaces `failure_classification.rs`, `observation_unavailable.rs`, `recovery_context.rs`, `uncertain_action_reconciliation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
