<!-- Offline-Sync pressure recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the pressure recovery contract for Offline Sync `backpressure`. The planned target `src/backpressure/pressure_recovery.rs` appears in the pinned master at source line 1898.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For pressure recovery, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Offline-Sync pressure recovery
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible pressure recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Separately verify this pressure recovery read model reports unavailable rather than making an unqualified owner result appear complete.
