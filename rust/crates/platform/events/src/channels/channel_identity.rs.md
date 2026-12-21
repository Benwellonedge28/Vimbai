<!-- Channel Identity typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the channel identity contract for Events `channels`. The pinned owner design declares `src/channels/channel_identity.rs` at line 902.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Keep channel identity pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
authorized connection and qualified scoped stream
   ↓
Channel Identity typed evidence
   ↓
live client messages and bounded catch-up
~~~

# Scalability

No semantic limit is imposed on eligible channel identity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A client reconnects after a queue gap. Authorized catch-up reproduces retained events once from original cursor; revoked scope cannot resume or learn result existence. For this typed boundary: Use three eligible synthetic rows in two pages for `Scope` A. Query the second page using the original `Cursor`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.


## Placement boundary clarification (NotRun)

This canonical channels identity description owns an opaque identity reference and declared namespace/scope/representation edition, not a live connection, grant or actual resume. Topics remains the separate declared topic-addressing owner. The earlier historical receipt/cursor/scope evidence requirements above remain applicable as refusal and observation boundaries, not methods of reconnecting or delivering. Synthetic channel reference C1 in scope S1 and C1 in S2 must retain distinct scoped references. Review of a descriptor with missing scope is unqualified; disclose no underlying record, identifier, count or payload, and do not connect, resume, publish, deliver or infer domain application.
