# Ownership

This file owns the alert pressure contract for Alerts `backpressure`. The planned target `src/backpressure/alert_pressure.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1787.


Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 1787; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Backpressure cannot silently erase occurrences or hide unprocessed evidence as resolved. Resume from the durable checkpoint within original scope. For alert pressure, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions.

Reconciliation rule: A pressure summary includes the covered window and separate pending and reviewed counts; no missing interval is counted as reviewed.

# Integration

```text
scoped alert queue and configured fair budget
   ↓
alert pressure
   ↓
authorized scheduler and pending projections
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible alert pressure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `CheckpointStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `budget_edition`, `pending_count`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): For nine recorded items, four reviewed and five pending in window W, return four reviewed and five pending; missing W2 remains unknown.

Apply [A06](../../ALERTS-ACCEPTANCE-169.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
