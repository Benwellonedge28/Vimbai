# Ownership

This file owns the planned storage responsibility of `src/restoration/preparation/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Validate actual bytes and restore compatibility, expected generation, destination scope and fresh authorization before any target mutation.

The pinned baseline does not contain this Rust file.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2317 for `rust/crates/adapters/database/src/restoration/preparation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Validate actual bytes and restore compatibility, expected generation, destination scope and fresh authorization before any target mutation. Intake the applicable `BackupRef, ScopeKey, CandidateGeneration, ExpectedTargetHead, RestoreReceiptRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Expose exactly the direct owner interfaces backup_validation.rs, schema_compatibility.rs, storage_capacity_validation.rs, restoration_authority_binding.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `backup_validation.rs.md`, `restoration_authority_binding.rs.md`, `schema_compatibility.rs.md`, `storage_capacity_validation.rs.md`.

# Integration

```text
Authorized manifest, archive bytes and target scope
   ↓
Database adapter restoration/preparation/mod
   ↓
Verified isolated destination or controlled promotion
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `SourceMismatch, ActivationConflict or RestoreIncomplete` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `BackupRef, ScopeKey, CandidateGeneration, ExpectedTargetHead, RestoreReceiptRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/restoration/preparation against its 4 declared direct children; omitting restoration_authority_binding.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db107-11](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-11).

Run [DB107-11](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-11) and a focused positive/negative check for the module rule: Validate actual bytes and restore compatibility, expected generation, destination scope and fresh authorization before any target mutation. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
