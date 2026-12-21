# Ownership

This file owns the webhook binding contract for Alerts `actions/bindings`. The planned target `src/actions/bindings/webhook_binding.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 1293.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1293](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1293).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For webhook binding, record the actions / bindings fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Webhook binding retains original alert request and opaque webhook-result reference independently. Missing qualified result or scope evidence returns pending/refused before dispatch.

# Integration

```text
authorized responder and immutable alert revision
   ↓
webhook binding
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible webhook binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Mock webhook request descriptor for alert A has no independent owner outcome. Action report stays unknown and no endpoint contacted.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
