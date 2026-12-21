<!-- Acknowledgement History; planned design only, no implementation claimed. -->

# Ownership

This file owns the acknowledgement history contract for Alerts `acknowledgements`. The planned target `src/acknowledgements/acknowledgement_history.rs` is declared in its pinned owner design, line 1165.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For acknowledgement history, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

# Integration

~~~text
authorized responder and immutable alert revision
   ↓
Acknowledgement History
   ↓
scoped follow-up and owning remediation service
~~~

# Scalability

No semantic limit is imposed on eligible acknowledgement history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A user acknowledges a late-import alert. It becomes acknowledged but stays unresolved until the import owner confirms repaired processing. In the acknowledgement history projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
