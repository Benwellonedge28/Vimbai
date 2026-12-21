<!-- Bandwidth requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the bandwidth requirements contract for Offline Sync `transport/requirements`. The pinned owner design declares `src/transport/requirements/bandwidth_requirements.rs` at line 1761.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Bandwidth targets remain explicit configured requirements, distinct from actual measured coverage. Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For bandwidth requirements, bind the transport / requirements record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Bandwidth requirements
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible bandwidth requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Isolated module check: A synthetic stream has sufficient scheduled capacity but no final observed chunk. Report configured target and incomplete transfer separately.
