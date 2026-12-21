<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `degraded_resolution.rs`, `failure_classification.rs`, `interrupted_activation.rs`, `interrupted_installation.rs`, `partial_transition.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `stale_evidence.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 1860.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. Expose the mapped local interfaces: `degraded_resolution.rs`, `failure_classification.rs`, `interrupted_activation.rs`, `interrupted_installation.rs`, `partial_transition.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `stale_evidence.rs`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `degraded_resolution.rs`, `failure_classification.rs`, `interrupted_activation.rs`, `interrupted_installation.rs`, `partial_transition.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `stale_evidence.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Src Resilience composition boundary
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unexpected health response formerly defaulted to full layout. Preserve legacy presentation if needed, but mark provider readiness unknown and admit no protected effect on that evidence. Exercise the composition with the verified neighboring interfaces `degraded_resolution.rs`, `failure_classification.rs`, `interrupted_activation.rs`, `interrupted_installation.rs`, `partial_transition.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `stale_evidence.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
