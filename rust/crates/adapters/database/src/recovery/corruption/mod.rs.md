# Ownership

This file owns the planned storage responsibility of `src/recovery/corruption/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Quarantine affected generation, preserve authorized evidence and require independent integrity checks before promotion.

The pinned baseline does not contain this Rust file.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2368 for `rust/crates/adapters/database/src/recovery/corruption/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Quarantine affected generation, preserve authorized evidence and require independent integrity checks before promotion. Intake the applicable `OperationId, SourceGeneration, RecoveryPoint, TargetGeneration, Outcome` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Expose exactly the direct owner interfaces corruption_detection.rs, damaged_record.rs, damaged_relationship.rs, damaged_index.rs, quarantine_binding.rs, corruption_recovery.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `corruption_detection.rs.md`, `corruption_recovery.rs.md`, `damaged_index.rs.md`, `damaged_record.rs.md`, `damaged_relationship.rs.md`, `quarantine_binding.rs.md`.

# Integration

```text
Verified recovery artifacts and durable workflow receipts
   ↓
Database adapter recovery/corruption/mod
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

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/recovery/corruption against its 6 declared direct children; omitting corruption_recovery.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db107-10](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-10).

Run [DB107-10](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-10) and a focused positive/negative check for the module rule: Quarantine affected generation, preserve authorized evidence and require independent integrity checks before promotion. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
