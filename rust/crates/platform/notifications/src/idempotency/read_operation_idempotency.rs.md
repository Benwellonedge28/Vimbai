<!-- Idempotency / read operation idempotency; planned design only, no implementation claimed. -->

# Ownership

This file owns the read operation idempotency contract for Notifications `idempotency`. The planned target `src/idempotency/read_operation_idempotency.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2243.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. For read operation idempotency, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
qualified notification intent and owner responses
   ↓
Idempotency / read operation idempotency
   ↓
durable delivery state and verified recipient review
~~~

# Scalability

No semantic limit is imposed on eligible read operation idempotency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/idempotency/read_operation_idempotency.rs, use an isolated fixture for this contract: For read operation idempotency, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
