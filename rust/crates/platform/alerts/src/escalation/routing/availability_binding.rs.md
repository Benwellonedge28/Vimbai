<!-- Availability Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the availability binding contract for Alerts `escalation/routing`. The planned target `src/escalation/routing/availability_binding.rs` is declared in its pinned owner design, line 1098.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For availability binding, record the escalation / routing fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
authorized responder and immutable alert revision
   ↓
Availability Binding
   ↓
scoped follow-up and owning remediation service
~~~

# Scalability

No semantic limit is imposed on eligible availability binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A user acknowledges a late-import alert. It becomes acknowledged but stays unresolved until the import owner confirms repaired processing. In the availability binding projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
