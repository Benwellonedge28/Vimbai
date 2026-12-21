# Ownership

This file owns the planned storage responsibility of `src/snapshots/verification/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Verify source generation, scope and component coverage plus key/edge lineage before qualifying a snapshot.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1824; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Verify source generation, scope and component coverage plus key/edge lineage before qualifying a snapshot. Intake the applicable `SnapshotId, ScopeKey, GenerationId, SchemaSet, ReadCut` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Snapshot verification facade preserves distinct checkpoint identity, coverage and source result grade. Direct child contracts: `checkpoint_consistency.rs`, `snapshot_completeness.rs`, `snapshot_verification.rs`.

# Integration

```text
Scoped read context and immutable cut
   ↓
Database adapter snapshots/verification/mod
   ↓
Snapshot-qualified read or recovery staging
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `ExpiredSnapshot, PermissionRevoked or MixedGeneration` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `SnapshotId, ScopeKey, GenerationId, SchemaSet, ReadCut`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Fixture checkpoint exists but content record comparison unavailable; show checkpoint and unresolved comparison.

Run [DB107-09](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-09) and a focused positive/negative check for the module rule: Verify source generation, scope and component coverage plus key/edge lineage before qualifying a snapshot. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
