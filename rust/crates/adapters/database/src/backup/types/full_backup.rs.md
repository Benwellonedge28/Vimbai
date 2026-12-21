<!-- Full backup; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/backup/types/full_backup.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Establish complete scoped population, including empty kinds, schema and cursor termination before marking full. The pinned baseline does not contain this Rust file. The pinned owner design declares `src/backup/types/full_backup.rs` at line 2266.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

The declared full kind does not itself establish complete captured coverage or restorable content. Establish complete scoped population, including empty kinds, schema and cursor termination before marking full. Intake the applicable `BackupPlanId, GenerationId, SourceCut, ScopeKey, ArtifactRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Authorized source storage cut
   ↓
Full backup
   ↓
Verified backup inventory or typed staged result
~~~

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

**Proposed; NotRun.** Archived integration scenario: Backup  /  NotRun. Force a per-kind export boundary with a required record beyond that boundary. Do not mark Complete until the full cut and edge inventory have been read; compare final reopened bytes before reporting integrity. Isolated module check: Provide a synthetic full-labeled archive missing one scoped collection and require an incomplete result, preserving the previous verified archive.
