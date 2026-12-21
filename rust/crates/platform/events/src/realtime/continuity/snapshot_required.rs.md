<!-- Snapshot Required; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot required contract for Events `realtime/continuity`. The planned target `src/realtime/continuity/snapshot_required.rs` is declared in its pinned owner design, line 1454.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Preserve the original snapshot required source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history.

# Integration

~~~text
authorized connection and qualified scoped stream
   ↓
Snapshot Required
   ↓
live client messages and bounded catch-up
~~~

# Scalability

No semantic limit is imposed on eligible snapshot required work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A client reconnects after a queue gap. Authorized catch-up reproduces retained events once from original cursor; revoked scope cannot resume or learn result existence. In the snapshot required projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
