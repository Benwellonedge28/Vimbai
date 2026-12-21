<!-- Overload behaviour; planned design only, no implementation claimed. -->

# Ownership

This file owns the overload behaviour contract for Offline Sync `backpressure`. The planned target `src/backpressure/overload_behaviour.rs` appears in the pinned master at source line 1897. The pinned owner design declares `src/backpressure/overload_behaviour.rs` at line 1897.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For overload behaviour, bind the backpressure record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Overload behaviour
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible overload behaviour work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Module assertion: With all transfer queue slots occupied, defer the missing range rather than discarding it or marking the partially transferred operation applied.
