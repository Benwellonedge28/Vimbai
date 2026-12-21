<!-- Partition Ownership Binding typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the partition ownership binding contract for Alerts `distributed/coordination`. The pinned owner design declares `src/distributed/coordination/partition_ownership_binding.rs` at line 1731.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For partition ownership binding, record the distributed / coordination fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Partition Ownership Binding typed evidence
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible partition ownership binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline restart repeats the same threshold event and suppresses another notification; one occurrence remains and both delivery attempts are traceable. For this typed boundary: Use three eligible synthetic rows in two pages for `alert_scope` A. Query the second page using the original `checkpoint`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
