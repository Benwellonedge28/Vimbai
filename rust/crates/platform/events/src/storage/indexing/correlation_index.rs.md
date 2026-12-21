<!-- Correlation Index typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the correlation index contract for Events `storage/indexing`. The pinned owner design declares `src/storage/indexing/correlation_index.rs` at line 818.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Carry correlation index with the exact qualified storage / indexing record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
approved scoped publish operation and storage owner
   ↓
Correlation Index typed evidence
   ↓
durable event and dispatch coordination
~~~

# Scalability

No semantic limit is imposed on eligible correlation index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Commit an event and lose the publish reply before relay. Read by original identity to recover one event and its pending dispatch. No duplicate publication; a broker outage is separate from durable acceptance. For this typed boundary: Use three eligible synthetic rows in two pages for `Scope` A. Query the second page using the original `Cursor`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
