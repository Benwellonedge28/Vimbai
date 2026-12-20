<!-- Src Streams Reading module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reading module interfaces, including `continuous_reader.rs`, `filtered_reader.rs`, `historical_reader.rs`, `stream_cursor.rs`, `stream_reader.rs`. The pinned owner design declares `src/streams/reading/mod.rs` at line 859.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Expose only declared child interfaces: `continuous_reader.rs`, `filtered_reader.rs`, `historical_reader.rs`, `stream_cursor.rs`, `stream_reader.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `continuous_reader.rs`, `filtered_reader.rs`, `historical_reader.rs`, `stream_cursor.rs`, `stream_reader.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved scoped publish operation and storage owner
   ↓
Src Streams Reading module boundary
   ↓
durable event and dispatch coordination
~~~

# Scalability

No semantic limit is imposed on eligible streams / reading module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Commit an event and lose the publish reply before relay. Read by original identity to recover one event and its pending dispatch. No duplicate publication; a broker outage is separate from durable acceptance. In a synthetic composition fixture, import each previously qualified child (`continuous_reader.rs`, `filtered_reader.rs`, `historical_reader.rs`, `stream_cursor.rs`, `stream_reader.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
