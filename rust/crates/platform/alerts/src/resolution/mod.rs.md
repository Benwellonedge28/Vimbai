# Ownership

This file owns the resolution module surface contract for Alerts `resolution`. The planned target `src/resolution/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1179.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1179](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1179).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. Expose the mapped local interfaces: `automatic/`, `manual/`, `resolution_context.rs`, `resolution_policy.rs`, `resolution_reason.rs`, `resolution_request.rs`, `verification/`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Resolution facade exposes local manual, automatic and evidence result interfaces, with resolution only as independently supplied matching owner outcome. Import performs no closure or action. Direct owner-local child contracts: `automatic/mod.rs.md`, `manual/mod.rs.md`, `resolution_context.rs.md`, `resolution_policy.rs.md`, `resolution_reason.rs.md`, `resolution_request.rs.md`, `verification/mod.rs.md`.

# Integration

```text
authorized responder and immutable alert revision
   ↓
resolution module surface
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A02](../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy unresolved alert has delivery and acknowledgement observations, but no resolution result. Facade retains unresolved.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
