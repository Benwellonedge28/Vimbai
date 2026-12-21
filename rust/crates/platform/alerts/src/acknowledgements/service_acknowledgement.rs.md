# Ownership

This file owns the service acknowledgement contract for Alerts `acknowledgements`. The planned target `src/acknowledgements/service_acknowledgement.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at pinned source line 1163.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For service acknowledgement, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

A service acknowledgment records receipt of a request and cannot substitute for user read or independent resolution.

# Integration

```text
authorized responder and immutable alert revision
   ↓
service acknowledgement
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible service acknowledgement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): The import service acknowledges a repair request while processing remains pending. Preserve the service receipt without reporting human read or an authoritative repair.

Shared acceptance context: Apply [A02](../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
