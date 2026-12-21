# Ownership

This file owns the dismissal module surface contract for Alerts `dismissal`. The planned target `src/dismissal/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1228.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1216](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1216).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. Expose the mapped local interfaces: `alert_feedback.rs`, `dismissal_authorisation.rs`, `dismissal_evidence.rs`, `dismissal_history.rs`, `dismissal_policy.rs`, `dismissal_reason.rs`, `dismissal_receipt.rs`, `dismissal_request.rs`, `duplicate_alert_binding.rs`, `false_positive.rs`, `false_positive_feedback.rs`, `feedback_history.rs`, `intelligence_feedback_binding.rs`, `missed_condition_feedback.rs`, `relevance_feedback.rs`, `rule_quality_feedback.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Dismissal facade exposes named request and observation interfaces while a missing owner qualification preserves existing occurrence and unresolved outcome. Import cannot dismiss anything. Direct owner-local child contracts: `dismissal_authorisation.rs.md`, `dismissal_evidence.rs.md`, `dismissal_history.rs.md`, `dismissal_policy.rs.md`, `dismissal_reason.rs.md`, `dismissal_receipt.rs.md`, `dismissal_request.rs.md`, `duplicate_alert_binding.rs.md`, `false_positive.rs.md`.

# Integration

```text
authorized responder and immutable alert revision
   ↓
dismissal module surface
   ↓
scoped follow-up and owning remediation service
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible dismissal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture requested dismissal lacks owner approval. Facade reports pending and retains original occurrence and prior state.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
