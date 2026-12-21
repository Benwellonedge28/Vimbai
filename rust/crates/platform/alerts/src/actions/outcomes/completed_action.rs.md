# Ownership

This file owns the completed action contract for Alerts `actions/outcomes`. The planned target `src/actions/outcomes/completed_action.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 1311.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For completed action, record the actions / outcomes fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Completion status requires a separate qualified outcome record associated with the original intent.

# Integration

```text
authorized responder and immutable alert revision
   ↓
completed action
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible completed action work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An accepted intent with an unrelated completion record remains incomplete in the read projection.

Apply [A02](../../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
