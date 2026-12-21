<!-- Queue pressure; planned design only, no implementation claimed. -->

# Ownership

This file owns the queue pressure contract for Offline Sync `backpressure`. The planned target `src/backpressure/queue_pressure.rs` appears in the pinned master at source line 1894. The pinned owner design declares `src/backpressure/queue_pressure.rs` at line 1894.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For queue pressure, bind the backpressure record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Queue pressure
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible queue pressure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Module assertion: After interruption, count queued ranges separately from the two durably acknowledged ranges; no queue item is equivalent to a committed range.
