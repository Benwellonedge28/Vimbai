# Ownership

This file owns the streams / types module surface contract for Events `streams/types`. The planned target `src/streams/types/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at pinned source line 850.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Expose only declared child interfaces: `book_stream.rs`, `domain_stream.rs`, `ephemeral_stream.rs`, `integration_stream.rs`, `organisation_stream.rs`, `platform_stream.rs`. Import does not render, publish, transmit or grant access.

Different stream types preserve stable scope and typed replay coverage; ephemeral observations cannot fill durable gaps.

# Integration

```text
approved scoped publish operation and storage owner
   ↓
streams / types module surface
   ↓
durable event and dispatch coordination
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible streams / types module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Local durable S1 lacks event 3, ephemeral S2 offers record labeled 3. Do not advance S1 or claim historical coverage.

Original acceptance context: Apply [B](../../../EVENTS-ACCEPTANCE-156.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
