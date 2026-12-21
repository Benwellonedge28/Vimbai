<!-- Database differential backup binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/backup/types/differential_backup_binding.rs`, identified in the Database design. Bind delta to exact verified base and cutoff; reject missing ancestors and ensure deduplication does not hide a required chunk. The pinned baseline does not contain this Rust file.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Bind delta to exact verified base and cutoff; reject missing ancestors and ensure deduplication does not hide a required chunk. Intake the applicable `BackupPlanId, GenerationId, SourceCut, ScopeKey, ArtifactRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Authorized source storage cut
   ↓
Database differential backup binding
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

**Proposed; NotRun.** **Backup / NotRun.** Force a per-kind export boundary with a required record beyond that boundary. Do not mark Complete until the full cut and edge inventory have been read; compare final reopened bytes before reporting integrity. Separately verify this differential backup binding read model reports unavailable rather than making an unqualified owner result appear complete.
