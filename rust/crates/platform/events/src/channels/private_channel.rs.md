# Ownership

This file owns the private channel contract for Events `channels`. The planned target `src/channels/private_channel.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 908.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:908](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L908).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Keep private channel pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

**File-specific invariant:** Private-channel descriptor records symbolic classification and declared channel ref/version only; not actual privacy decision, membership or live delivery. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorized connection and qualified scoped stream
   ↓
private channel
   ↓
live client messages and bounded catch-up
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible private channel work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../EVENTS-ACCEPTANCE-156.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** C1/v1 private label and C1/v2 classification absent. Preserve unknown for v2, reveal no records.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
