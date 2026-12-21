<!-- Channel Registry evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the channel registry contract for Events `channels`. The pinned owner design declares `src/channels/channel_registry.rs` at line 903.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Keep channel registry pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
authorized connection and qualified scoped stream
   ↓
Channel Registry evidence boundary
   ↓
live client messages and bounded catch-up
~~~

# Scalability

No semantic limit is imposed on eligible channel registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A client reconnects after a queue gap. Authorized catch-up reproduces retained events once from original cursor; revoked scope cannot resume or learn result existence. Proposed file-specific synthetic fixture: An alias reused across namespaces A and B yields distinct canonical identities; unscoped query remains ambiguous.


## Placement boundary clarification (NotRun)

The canonical channel registry is the source of channel descriptor references and their namespace and catalogue revision, distinct from topic addressing and observed transport or consumer effects. Preserve the original historical case and alias fixture above, without taking the catalogue as delivery, connection, disclosure, membership or authority evidence.

Synthetic fixture: channel descriptor C1 and topic descriptor T1 share display label Example; C1 carries supplied catalogue edition R1 and T1 carries an independent namespace reference. Readback preserves two distinct references and retains supplied delivery observation Unknown, with no connection, stream, subscription or request.
