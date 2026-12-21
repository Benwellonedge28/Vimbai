# Ownership

This file owns the deadlines module surface contract for Alerts `deadlines`. The planned target `src/deadlines/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1248.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. Expose the mapped local interfaces: `acknowledgement_target.rs`, `approaching_deadline.rs`, `attention_window.rs`, `business_calendar_binding.rs`, `deadline_evaluation.rs`, `deadline_policy.rs`, `deadline_recovery.rs`, `deadline_reference.rs`, `missed_deadline.rs`, `overdue_condition.rs`, `pause_policy.rs`, `recurring_deadline.rs`, `resolution_target.rs`, `response_deadline.rs`, `target_breach.rs`, `target_statistics.rs`, `timezone_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Deadline projections distinguish the due instant from recorded completion and acknowledgement.

# Integration

```text
authorized responder and immutable alert revision
   ↓
deadlines module surface
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible deadlines module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A deadline date has passed but completion evidence is absent; mark incomplete rather than completed.

Apply [A02](../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
