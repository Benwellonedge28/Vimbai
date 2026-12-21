<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `bulkhead_binding.rs`, `callback_reconciliation.rs`, `checkpoint_recovery.rs`, `circuit_breaker_binding.rs`, `connectivity_unavailable.rs`, `dependency_health_binding.rs`, `failover_binding.rs`, `failure_classification.rs`, `local_continuity.rs`, `missed_schedule_recovery.rs`, `provider_unavailable.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `resilience_verification.rs`, `uncertain_provider_outcome.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 2395.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `bulkhead_binding.rs`, `callback_reconciliation.rs`, `checkpoint_recovery.rs`, `circuit_breaker_binding.rs`, `connectivity_unavailable.rs`, `degraded_delivery.rs`, `dependency_health_binding.rs`, `expired_delivery_claim.rs`, `failover_binding.rs`, `failure_classification.rs`, `incomplete_fanout.rs`, `incomplete_notification.rs`, `interrupted_delivery.rs`, `local_continuity.rs`, `missed_schedule_recovery.rs`, `pending_digest_recovery.rs`, `provider_unavailable.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `resilience_verification.rs`, `uncertain_provider_outcome.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `bulkhead_binding.rs`, `callback_reconciliation.rs`, `checkpoint_recovery.rs`, `circuit_breaker_binding.rs`, `connectivity_unavailable.rs`, `dependency_health_binding.rs`, `failover_binding.rs`, `failure_classification.rs`, `local_continuity.rs`, `missed_schedule_recovery.rs`, `provider_unavailable.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `resilience_verification.rs`, `uncertain_provider_outcome.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified notification intent and owner responses
   ↓
Src Resilience composition boundary
   ↓
durable delivery state and verified recipient review
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Commit a synthetic delivery attempt then lose reply. Resolve by original operation; report the exact provider state once without duplicate send. An expired intent remains expired rather than switching channel. Exercise the composition with the verified neighboring interfaces `bulkhead_binding.rs`, `callback_reconciliation.rs`, `checkpoint_recovery.rs`, `circuit_breaker_binding.rs`, `connectivity_unavailable.rs`, `dependency_health_binding.rs`, `failover_binding.rs`, `failure_classification.rs`, `local_continuity.rs`, `missed_schedule_recovery.rs`, `provider_unavailable.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `resilience_verification.rs`, `uncertain_provider_outcome.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
