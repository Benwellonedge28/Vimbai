# Ownership

This file owns the realtime / statistics module surface contract for Events `realtime/statistics`. The planned target `src/realtime/statistics/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1458.

Exact repository placement verified against [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) line 1458 for `rust/crates/platform/events/src/realtime/statistics/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Expose only declared child interfaces: `acknowledgement_statistics.rs`, `channel_statistics.rs`, `connection_statistics.rs`, `enqueue_statistics.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: acknowledgement_statistics.rs, channel_statistics.rs, connection_statistics.rs, enqueue_statistics.rs. Statistics interfaces carry aggregate observed metrics, not evidence of qualified consumer effect or individual tracking. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `acknowledgement_statistics.rs.md`, `channel_statistics.rs.md`, `connection_statistics.rs.md`, `enqueue_statistics.rs.md`.

# Integration

```text
authorized connection and qualified scoped stream
   ↓
realtime / statistics module surface
   ↓
live client messages and bounded catch-up
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible realtime / statistics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic aggregate sample reports two received observations and zero confirmed application observations; keep both counts distinct.

Case trace: [e](../../../EVENTS-ACCEPTANCE-156.md#e).

Apply [E](../../../EVENTS-ACCEPTANCE-156.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
