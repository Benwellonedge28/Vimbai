# Ownership

This file owns the planned storage responsibility of `src/backup/types/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Select logical, physical or differential capability with declared portability and verification profile; do not silently substitute a type.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2265; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Select logical, physical or differential capability with declared portability and verification profile; do not silently substitute a type. Intake the applicable `BackupPlanId, GenerationId, SourceCut, ScopeKey, ArtifactRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Backup type catalogue records declared backup class and source cut independently of actual archive readiness. Direct child contracts: `differential_backup_binding.rs`, `full_backup.rs`, `incremental_backup_binding.rs`, `logical_backup.rs`, `physical_backup_binding.rs`.

# Integration

```text
Authorized source storage cut
   ↓
Database adapter backup/types/mod
   ↓
Verified backup inventory or typed staged result
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `CoverageGap, InputCutMismatch or HoldUnresolved` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `BackupPlanId, GenerationId, SourceCut, ScopeKey, ArtifactRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Fake backup type full and no archive readback; report declaration and unqualified backup.

Run [DB107-01](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-01) and a focused positive/negative check for the module rule: Select logical, physical or differential capability with declared portability and verification profile; do not silently substitute a type. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
