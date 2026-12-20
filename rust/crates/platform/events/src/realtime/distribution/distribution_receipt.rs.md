<!-- Distribution Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the distribution receipt contract for Events `realtime/distribution`. The pinned owner design declares `src/realtime/distribution/distribution_receipt.rs` at line 1447.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Keep distribution receipt pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
authorized connection and qualified scoped stream
   ↓
Distribution Receipt
   ↓
live client messages and bounded catch-up
~~~

# Scalability

No semantic limit is imposed on eligible distribution receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A client reconnects after a queue gap. Authorized catch-up reproduces retained events once from original cursor; revoked scope cannot resume or learn result existence. For the distribution receipt boundary, assert the named invariant without changing owner state; record missing coverage separately.
