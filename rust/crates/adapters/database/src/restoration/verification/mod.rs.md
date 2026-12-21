# Ownership

This file owns the planned storage responsibility of `src/restoration/verification/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Reopen staged store and verify manifest, scoped identities, graph joins and equivalent financial evidence before proposing promotion.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2333; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Reopen staged store and verify manifest, scoped identities, graph joins and equivalent financial evidence before proposing promotion. Intake the applicable `BackupRef, ScopeKey, CandidateGeneration, ExpectedTargetHead, RestoreReceiptRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Restore verification facade retains isolated readback, selected snapshot and activation grade independently. Direct child contracts: `checkpoint_verification.rs`, `domain_verification_binding.rs`, `ledger_verification_binding.rs`, `record_verification.rs`, `relationship_verification.rs`, `restoration_verification.rs`.

# Integration

```text
Authorized manifest, archive bytes and target scope
   ↓
Database adapter restoration/verification/mod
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

File-specific proposed acceptance (NotRun): Fake restored snapshot S verified but activation absent; report verified restored copy and pending activation.

Run [DB107-11](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-11) and a focused positive/negative check for the module rule: Reopen staged store and verify manifest, scoped identities, graph joins and equivalent financial evidence before proposing promotion. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
