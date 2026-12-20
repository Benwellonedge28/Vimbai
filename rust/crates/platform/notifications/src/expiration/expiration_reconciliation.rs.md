<!-- Expiration / expiration reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped expiration reconciliation administrative record or status rule. For expiration reconciliation, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. For expiration reconciliation, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
qualified notification intent and owner responses
   ↓
Expiration / expiration reconciliation
   ↓
Authorized internal review or read-only status consumer; source context: durable delivery state and verified recipient review
~~~

# Scalability

No semantic limit is imposed on eligible expiration reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: For expiration reconciliation, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
