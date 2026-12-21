# Ownership

This file owns the interrupted evaluation contract for Alerts `recovery`. The planned target `src/recovery/interrupted_evaluation.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1854.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1854](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1854).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For interrupted evaluation, record the resilience fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** An interrupted evaluation observation keeps the original condition ID and evidence cut, and distinguishes interrupted from a valid negative condition.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
interrupted evaluation
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible interrupted evaluation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A03](../../ALERTS-ACCEPTANCE-169.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock evaluations have same condition label: E1 interrupted and E2 completed with negative observation, so the view retains distinct statuses.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a03`. This is design qualification only; execution and owner acceptance remain NotRun.
