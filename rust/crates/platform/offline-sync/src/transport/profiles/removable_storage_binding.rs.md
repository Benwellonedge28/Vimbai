<!-- Offline-Sync removable storage binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the removable storage binding contract for Offline Sync `transport/profiles`. The planned target `src/transport/profiles/removable_storage_binding.rs` appears in the pinned master at source line 1754.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For removable storage binding, bind the transport / profiles record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Offline-Sync removable storage binding
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible removable storage binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Separately verify this removable storage binding read model reports unavailable rather than making an unqualified owner result appear complete.
