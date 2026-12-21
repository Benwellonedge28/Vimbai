<!-- Tenant pressure; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant pressure contract for Offline Sync `backpressure`. The planned target `src/backpressure/tenant_pressure.rs` appears in the pinned master at source line 1893. The pinned owner design declares `src/backpressure/tenant_pressure.rs` at line 1893.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For tenant pressure, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Tenant pressure
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible tenant pressure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Module assertion: Scope pressure to the fixture tenant; another tenant's permitted transfer continues without seeing IDs or pending contents from the deferred work.
