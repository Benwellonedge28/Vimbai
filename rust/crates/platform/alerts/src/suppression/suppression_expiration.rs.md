<!-- Suppression / suppression expiration; planned design only, no implementation claimed. -->

# Ownership

This file owns the suppression expiration contract for Alerts `suppression`. The planned target `src/suppression/suppression_expiration.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1018.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For suppression expiration, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Suppression / suppression expiration
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible suppression expiration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/suppression/suppression_expiration.rs, use an isolated fixture for this contract: For suppression expiration, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
