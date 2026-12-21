# Ownership

This file owns the expired evaluation claim contract for Alerts `recovery`. The planned target `src/recovery/expired_evaluation_claim.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1857.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1857](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1857).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. For expired evaluation claim, record the resilience fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Expired evaluation claim report records the historical claim reference and expiry observation, independently of any evaluation result.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
expired evaluation claim
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible expired evaluation claim work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** A mock claim C expired at report cut E and evaluation outcome is absent, while D has separate observed result. View preserves expired C and unknown outcome, no claim mutation.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a03`. This is design qualification only; execution and owner acceptance remain NotRun.
