<!-- Severity query scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the severity query contract for Alerts `storage`. The pinned owner design declares `src/storage/severity_query.rs` at line 1903.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For severity query, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Severity query scoped evidence
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible severity query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Count only matching high observations; absent severity remains separately visible.
