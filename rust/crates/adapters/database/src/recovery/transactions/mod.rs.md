# Ownership

This file owns the planned storage responsibility of `src/recovery/transactions/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Distinguish known abort, confirmed original commit and unresolved return; lookup stable key instead of resubmitting ambiguous effect.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2361; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Distinguish known abort, confirmed original commit and unresolved return; lookup stable key instead of resubmitting ambiguous effect. Intake the applicable `OperationId, SourceGeneration, RecoveryPoint, TargetGeneration, Outcome` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Recovered operation evidence preserves original transaction identity and uncertain status. Direct child contracts: `interrupted_transaction.rs`, `operation_recovery.rs`, `transaction_reconciliation.rs`, `uncertain_commit.rs`.

# Integration

```text
Verified recovery artifacts and durable workflow receipts
   ↓
Database adapter recovery/transactions/mod
   ↓
Recovery decision or isolated candidate
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `CorruptGeneration, OutcomeUnknown or MissingLineage` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `OperationId, SourceGeneration, RecoveryPoint, TargetGeneration, Outcome`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Recover T7 with missing confirmed outcome; expect unknown T7, no fabricated new T8.

Run [DB107-10](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-10) and a focused positive/negative check for the module rule: Distinguish known abort, confirmed original commit and unresolved return; lookup stable key instead of resubmitting ambiguous effect. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
