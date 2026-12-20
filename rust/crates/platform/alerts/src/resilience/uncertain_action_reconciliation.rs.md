<!-- Uncertain Action Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the uncertain action reconciliation contract for Alerts `resilience`. The pinned owner design declares `src/resilience/uncertain_action_reconciliation.rs` at line 1861.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For uncertain action reconciliation, record the resilience fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Uncertain Action Reconciliation
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible uncertain action reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline restart repeats the same threshold event and suppresses another notification; one occurrence remains and both delivery attempts are traceable. For the uncertain action reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
