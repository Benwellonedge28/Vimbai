<!-- Streams / stream recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the stream recovery contract for Events `streams/lifecycle`. The planned target `src/streams/lifecycle/stream_recovery.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 879.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. For stream recovery, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
approved scoped publish operation and storage owner
   ↓
Streams / stream recovery
   ↓
durable event and dispatch coordination
~~~

# Scalability

No semantic limit is imposed on eligible stream recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/streams/lifecycle/stream_recovery.rs, use an isolated fixture for this contract: For stream recovery, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
