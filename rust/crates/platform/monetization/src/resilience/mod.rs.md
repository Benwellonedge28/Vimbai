<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `backoff.rs`, `bulkhead.rs`, `checkpoint.rs`, `circuit_breaker.rs`, `degraded_mode.rs`, `failover.rs`, `timeout_policy.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 1808.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. Expose the mapped local interfaces: `backoff.rs`, `bulkhead.rs`, `checkpoint.rs`, `circuit_breaker.rs`, `degraded_mode.rs`, `disaster_recovery/`, `failover.rs`, `recovery/`, `retry.rs`, `timeout_policy.rs`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `backoff.rs`, `bulkhead.rs`, `checkpoint.rs`, `circuit_breaker.rs`, `degraded_mode.rs`, `failover.rs`, `timeout_policy.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
durable original merchant intent and scoped entitlement state
   ↓
Src Resilience composition boundary
   ↓
recovery and portability owners
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose the response after a verified subscription commit. Retrieve the original result on retry; do not request a second charge or create a second active subscription. Exercise the composition with the verified neighboring interfaces `backoff.rs`, `bulkhead.rs`, `checkpoint.rs`, `circuit_breaker.rs`, `degraded_mode.rs`, `failover.rs`, `timeout_policy.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
