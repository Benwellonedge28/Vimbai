<!-- Distributed / distributed alert context; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed alert context contract for Alerts `distributed`. The planned target `src/distributed/distributed_alert_context.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1724.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For distributed alert context, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
scoped fingerprint and durable occurrence history
   ↓
Distributed / distributed alert context
   ↓
alert continuation and recovery
~~~

# Scalability

No semantic limit is imposed on eligible distributed alert context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/distributed/distributed_alert_context.rs, use an isolated fixture for this contract: For distributed alert context, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
