# Ownership

This file owns the workflow binding contract for Alerts `actions/bindings`. The planned target `src/actions/bindings/workflow_binding.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 1294.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1294](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1294).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For workflow binding, record the actions / bindings fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Workflow binding records exact requested workflow identity and input revision separately from owner-reported execution outcome. Unknown result never implies completion.

# Integration

```text
authorized responder and immutable alert revision
   ↓
workflow binding
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible workflow binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A02](../../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic workflow request W references edition 3; result reference names edition 2. Expected mismatch and unresolved current outcome, no workflow run.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
