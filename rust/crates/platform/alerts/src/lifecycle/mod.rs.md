# Ownership

This file owns the lifecycle module surface contract for Alerts `lifecycle`. The planned target `src/lifecycle/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at pinned source line 848.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. Expose the mapped local interfaces: `acknowledgement.rs`, `activation.rs`, `alert_state.rs`, `archival.rs`, `assignment.rs`, `dismissal.rs`, `expiration.rs`, `investigation_binding.rs`, `lifecycle_policy.rs`, `lifecycle_verification.rs`, `reopening.rs`, `resolution.rs`, `state_transition.rs`, `transition_guard.rs`, `transition_history.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Track current alert lifecycle without rewriting earlier acknowledgment history.

# Integration

```text
authorized responder and immutable alert revision
   ↓
lifecycle module surface
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An alert acknowledged in revision R1 subsequently reopened in R2 keeps both records; acknowledgment is not final resolution.

Original acceptance context: Apply [A02](../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
