# Ownership

This file owns the suppression module surface contract for Alerts `suppression`. The planned target `src/suppression/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1011.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1011](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1011).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. Expose the mapped local interfaces: `maintenance_exception.rs`, `maintenance_expiration.rs`, `maintenance_suppression.rs`, `maintenance_window_binding.rs`, `planned_outage_binding.rs`, `post_maintenance_evaluation.rs`, `suppressed_occurrence.rs`, `suppression_authorisation.rs`, `suppression_context.rs`, `suppression_expiration.rs`, `suppression_history.rs`, `suppression_policy.rs`, `suppression_reason.rs`, `suppression_rule.rs`, `suppression_window.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Suppression facade declares local policy and observation interface types. Missing owner qualification cannot suppress an occurrence, and importing preserves existing condition evidence. Direct owner-local child contracts: `suppressed_occurrence.rs.md`, `suppression_authorisation.rs.md`, `suppression_context.rs.md`, `suppression_expiration.rs.md`, `suppression_history.rs.md`, `suppression_policy.rs.md`, `suppression_reason.rs.md`, `suppression_rule.rs.md`, `suppression_window.rs.md`.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
suppression module surface
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible suppression module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy mandatory occurrence O has suppression request lacking independent qualification. Report blocked, O retained and unresolved.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a03`. This is design qualification only; execution and owner acceptance remain NotRun.
