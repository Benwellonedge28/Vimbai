# Ownership

This file owns the assignment module surface contract for Alerts `assignment`. The planned target `src/assignment/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1132.

Exact repository placement verified against pinned master line 1132; planned design only, not implementation evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. Expose the mapped local interfaces: `assignment.rs`, `assignment_acceptance.rs`, `assignment_context.rs`, `assignment_history.rs`, `assignment_policy.rs`, `assignment_resolution.rs`, `assignment_verification.rs`, `delegation_binding.rs`, `reassignment.rs`, `responsible_role_binding.rs`, `responsible_subject.rs`, `team_binding.rs`, `unassigned_alert.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Compose verified assignment descriptors, retaining proposed responsibility separate from owner-confirmed acceptance. Direct verified child set: assignment.rs, assignment_policy.rs, assignment_context.rs, responsible_subject.rs, responsible_role_binding.rs, team_binding.rs, assignment_resolution.rs, assignment_acceptance.rs, reassignment.rs, delegation_binding.rs, unassigned_alert.rs, assignment_history.rs, assignment_verification.rs.

# Integration

```text
authorized responder and immutable alert revision
   ↓
assignment module surface
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible assignment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An assignment changes from A to B but acceptance remains from A; show B proposed but unconfirmed.

Apply [A02](../../ALERTS-ACCEPTANCE-169.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
