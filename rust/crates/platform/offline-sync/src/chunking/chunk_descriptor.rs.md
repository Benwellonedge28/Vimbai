<!-- Chunking / chunk descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the chunk descriptor contract for Offline Sync `chunking`. The planned target `src/chunking/chunk_descriptor.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1652.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For chunk descriptor, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Chunking / chunk descriptor
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible chunk descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/chunking/chunk_descriptor.rs, use an isolated fixture for this contract: For chunk descriptor, bind original scoped identity and durable evidence; resume only the qualified range or operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
