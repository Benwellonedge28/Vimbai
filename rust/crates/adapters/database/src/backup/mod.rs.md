# Ownership

This file owns the planned storage responsibility of `src/backup/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Route backup requests and emit separately identifiable request, artifact and verification receipts; do not expose a staged backup as restorable.

The pinned baseline does not contain this Rust file.

[dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/dump.rs) captures capped per-kind rows and then separately reads edges. Restore reinstates records before edges, makes stored sessions inactive, and requalifies designated restored records. Neither the resulting count nor the logical dump alone proves an isolated, complete recovery.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 2257; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Route backup requests and emit separately identifiable request, artifact and verification receipts; do not expose a staged backup as restorable. Intake the applicable `BackupPlanId, GenerationId, SourceCut, ScopeKey, ArtifactRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Backup facade distinguishes type, execution observation, retention and archive verification grade. Direct child contracts: `backup_checkpoint.rs`, `backup_configuration.rs`, `backup_identity.rs`, `backup_manifest.rs`, `backup_scope.rs`, `execution/mod.rs`, `retention/mod.rs`, `types/mod.rs`, `verification/mod.rs`.

# Integration

```text
Authorized source storage cut
   ↓
Database adapter backup/mod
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

File-specific proposed acceptance (NotRun): Fake backup descriptor and completed job, restore test NotRun; show distinct states, no universal recoverability.

Run [DB107-01](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-01) and a focused positive/negative check for the module rule: Route backup requests and emit separately identifiable request, artifact and verification receipts; do not expose a staged backup as restorable. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
