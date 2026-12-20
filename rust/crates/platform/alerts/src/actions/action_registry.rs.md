<!-- Action Registry completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the action registry contract for Alerts `actions`. The pinned owner design declares `src/actions/action_registry.rs` at line 1285.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For action registry, record the actions fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
authorized responder and immutable alert revision
   ↓
Action Registry completeness evidence
   ↓
scoped follow-up and owning remediation service
~~~

# Scalability

No semantic limit is imposed on eligible action registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A user acknowledges a late-import alert. It becomes acknowledged but stays unresolved until the import owner confirms repaired processing. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
