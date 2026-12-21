<!-- Authorised Query Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorised query projection contract for Alerts `queries`. The planned target `src/queries/authorised_query_projection.rs` is declared in its pinned owner design, line 1912.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For authorised query projection, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Authorised Query Projection
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible authorised query projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline restart repeats the same threshold event and suppresses another notification; one occurrence remains and both delivery attempts are traceable. In the authorised query projection projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
