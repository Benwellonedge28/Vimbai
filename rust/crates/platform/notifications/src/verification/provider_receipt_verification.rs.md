<!-- Verification / provider receipt verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the provider receipt verification contract for Notifications `verification`. The planned target `src/verification/provider_receipt_verification.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2677.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Keep provider receipt verification pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
qualified notification intent and owner responses
   ↓
Verification / provider receipt verification
   ↓
durable delivery state and verified recipient review
~~~

# Scalability

No semantic limit is imposed on eligible provider receipt verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/verification/provider_receipt_verification.rs, use an isolated fixture for this contract: Keep provider receipt verification pinned to authorized edition, recipient scope and original operation. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
