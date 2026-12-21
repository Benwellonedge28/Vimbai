# Ownership

This file owns the pressure recovery contract for Alerts `backpressure`. The planned target `src/backpressure/pressure_recovery.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at pinned source line 1796.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Backpressure cannot silently erase occurrences or hide unprocessed evidence as resolved. Resume from the durable checkpoint within original scope. For pressure recovery, resolve the original scoped identity and durable checkpoint. Preserve unresolved outcomes; never infer failure or success after a lost reply.

Pressure recovery starts from the last durable per-scope admission checkpoint and never treats deferred occurrences as lost or already committed.

# Integration

```text
scoped alert queue and configured fair budget
   ↓
pressure recovery
   ↓
authorized scheduler and pending projections
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible pressure recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `CheckpointStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `budget_edition`, `pending_count`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stop after accepting two items and deferring a third. Resume from the exact checkpoint and surface the third once; the initial two remain unchanged.

Original acceptance context: Apply [A06](../../ALERTS-ACCEPTANCE-169.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
