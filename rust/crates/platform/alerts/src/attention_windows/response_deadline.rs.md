<!-- Attention Windows / response deadline; planned design only, no implementation claimed. -->

# Ownership

This file owns the response deadline contract for Alerts `attention_windows`. The planned target `src/attention_windows/response_deadline.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1265.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Delivery, read, acknowledgement, assignment, dismissal and independently verified resolution are separate. Deadlines create review intent only, not authority to execute. For response deadline, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
authorized responder and immutable alert revision
   ↓
Attention Windows / response deadline
   ↓
scoped follow-up and owning remediation service
~~~

# Scalability

No semantic limit is imposed on eligible response deadline work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AlertEditionStale`, `ResolutionUnverified`, `ResponderUnauthorized`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_id`, `revision`, `assignee_ref`, `acknowledgement_ref`, `resolution_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/attention_windows/response_deadline.rs, use an isolated fixture for this contract: For response deadline, record transport, receiver processing and owner effect separately, using the same scoped original operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
