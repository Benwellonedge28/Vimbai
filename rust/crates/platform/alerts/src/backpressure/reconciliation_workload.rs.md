<!-- Backpressure / reconciliation workload; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation workload contract for Alerts `backpressure`. The planned target `src/backpressure/reconciliation_workload.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1804.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Backpressure cannot silently erase occurrences or hide unprocessed evidence as resolved. Resume from the durable checkpoint within original scope. For reconciliation workload, record the backpressure fact with effective scope and source edition. A request or transport result cannot advance independent business state. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
scoped alert queue and configured fair budget
   ↓
Backpressure / reconciliation workload
   ↓
authorized scheduler and pending projections
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `CheckpointStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `budget_edition`, `pending_count`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/backpressure/reconciliation_workload.rs, use an isolated fixture for this contract: For reconciliation workload, record the backpressure fact with effective scope and source edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
