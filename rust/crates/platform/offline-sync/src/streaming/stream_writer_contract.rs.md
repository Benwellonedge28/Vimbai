<!-- Stream writer contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the stream writer contract contract for Offline Sync `streaming`. The pinned owner design declares `src/streaming/stream_writer_contract.rs` at line 1635.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Writer qualifiers include confirmed same-scope transfer prefix and outstanding ranges explicitly. Advance the durable checkpoint only after the designated durable owner receipt. Apply configured limits and resume in scope; partial upload does not activate a state change. For stream writer contract, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

# Integration

~~~text
authorized session and bounded transfer chunks
   ↓
Stream writer contract
   ↓
sync staging and receipt reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible stream writer contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CursorStale`, `MissingChunk`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `scope_ref`, `resume_cursor`, `checkpoint_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream. Isolated module check: Staged local chunks 1–4, observed accepted only through chunk 2. Show incomplete continuation for 3 and 4, no external effect inferred.
