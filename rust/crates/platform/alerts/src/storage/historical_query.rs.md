<!-- Historical query scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical query contract for Alerts `storage`. The pinned owner design declares `src/storage/historical_query.rs` at line 1909.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For historical query, record the storage fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Historical query scoped evidence
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible historical query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A prior cut retains old rule revision and qualified result after a rule change.
