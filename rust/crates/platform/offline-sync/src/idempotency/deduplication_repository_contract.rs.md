<!-- Deduplication repository contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the deduplication repository contract contract for Offline Sync `idempotency`. The planned target `src/idempotency/deduplication_repository_contract.rs` appears in the pinned master at source line 1500. The pinned owner design declares `src/idempotency/deduplication_repository_contract.rs` at line 1500.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Separate local save, transport acceptance, durable sync storage, owner application and posting. Resolve unknown effects by original scoped ID; same identity with changed payload is conflict, not retry. For deduplication repository contract, bind the idempotency record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
source operation and versioned change references
   ↓
Deduplication repository contract
   ↓
authorized delivery and qualified effect lookup
~~~

# Scalability

No semantic limit is imposed on eligible deduplication repository contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PayloadConflict`, `OutcomeUnknown`, `SequenceGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `change_digest_ref`, `stream_sequence`, `causal_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Lose the reply after durable owner application. Lookup yields the same original result; a second submission is not applied and the replica does not infer posting from transport ACK. Module assertion: Look up the original durable owner result after lost reply. Two attempt rows remain observable, but persist only one original effect key and no duplicate outcome.
