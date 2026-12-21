# Ownership

This file owns the inconsistent trigger counter contract for Alerts `recovery`. The planned target `src/recovery/inconsistent_trigger_counter.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1856.

Exact repository placement verified against pinned master line 1856; planned design only, not implementation evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For inconsistent trigger counter, record the resilience fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Counter mismatch is an evidence inconsistency, not permission to modify authoritative history.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
inconsistent trigger counter
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible inconsistent trigger counter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A report counter says 3 while two source occurrence IDs are present; report inconsistency and do not fabricate third.

Apply [A03](../../ALERTS-ACCEPTANCE-169.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
