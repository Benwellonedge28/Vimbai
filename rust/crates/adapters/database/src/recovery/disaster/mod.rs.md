# Ownership

This file owns the planned storage responsibility of `src/recovery/disaster/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Select explicitly approved recovery point and target, recording actual data loss and required independent restore verification.

The pinned baseline does not contain this Rust file.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2384 for `rust/crates/adapters/database/src/recovery/disaster/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Select explicitly approved recovery point and target, recording actual data loss and required independent restore verification. Intake the applicable `OperationId, SourceGeneration, RecoveryPoint, TargetGeneration, Outcome` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Expose exactly the direct owner interfaces disaster_recovery_binding.rs, recovery_source_selection.rs, recovery_point_binding.rs, recovery_time_binding.rs, disaster_recovery_verification.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `disaster_recovery_binding.rs.md`, `disaster_recovery_verification.rs.md`, `recovery_point_binding.rs.md`, `recovery_source_selection.rs.md`, `recovery_time_binding.rs.md`.

# Integration

```text
Verified recovery artifacts and durable workflow receipts
   ↓
Database adapter recovery/disaster/mod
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

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/recovery/disaster against its 5 declared direct children; omitting disaster_recovery_verification.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db107-10](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-10).

Run [DB107-10](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-10) and a focused positive/negative check for the module rule: Select explicitly approved recovery point and target, recording actual data loss and required independent restore verification. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
