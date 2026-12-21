<!-- Attempt History evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the attempt history contract for Notifications `delivery/attempts`. The pinned owner design declares `src/delivery/attempts/attempt_history.rs` at line 1299.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Append status and owner evidence by original delivery and attempt without erasing prior refusal. Do not show protected endpoint addresses in general diagnostics.

# Integration

~~~text
qualified notification intent and owner responses
   ↓
Attempt History evidence shape
   ↓
durable delivery state and verified recipient review
~~~

# Scalability

No semantic limit is imposed on eligible attempt history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Commit a synthetic delivery attempt then lose reply. Resolve by original operation; report the exact provider state once without duplicate send. An expired intent remains expired rather than switching channel. Independently at this leaf, exercise the declared output fields: Keep the qualified Outcome for edition A. When edition B is staged but has no independent source result, return B as unqualified in Outcome; matching displayed values do not move the old evidence to B. Observe no owner write.
