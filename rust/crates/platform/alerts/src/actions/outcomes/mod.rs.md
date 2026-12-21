# Ownership

This file owns the actions / outcomes module surface contract for Alerts `actions/outcomes`. The planned target `src/actions/outcomes/mod.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 1308.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. Expose the mapped local interfaces: `accepted_action.rs`, `action_receipt.rs`, `completed_action.rs`, `failed_action.rs`, `pending_action.rs`, `uncertain_action.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Expose acceptance, completion, failure, pending and uncertainty as distinct read-only records.

# Integration

```text
authorized responder and immutable alert revision
   ↓
actions / outcomes module surface
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible actions / outcomes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two intent records, one accepted and one uncertain, retain their separate classifications without an inferred completion.

Apply [A02](../../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
