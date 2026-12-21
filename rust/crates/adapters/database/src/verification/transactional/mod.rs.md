# Ownership

This file owns the planned storage responsibility of `src/verification/transactional/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Exercise rollback, conflicting retries and reply loss on capable backends; absence of a backend or receipt capability cannot count as Pass.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 3049; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Exercise rollback, conflicting retries and reply loss on capable backends; absence of a backend or receipt capability cannot count as Pass. Intake the applicable `ProviderProfile, CaseId, ExpectedCut, ObservedCut, ResultDisposition` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Transaction verification facade separates atomicity, durability, isolation and duplicate-result evidence and requires distinct observed coverage. Direct child contracts: `atomicity_verification.rs`, `commitment_verification.rs`, `durability_verification.rs`, `idempotency_verification.rs`, `isolation_verification.rs`.

# Integration

```text
Exact fixture inputs and independent store reads
   ↓
Database adapter verification/transactional/mod
   ↓
Capability qualification and release gate
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `NotRun, VerificationMismatch or UnsupportedCapability` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `ProviderProfile, CaseId, ExpectedCut, ObservedCut, ResultDisposition`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Fake suite atomicity Pass, durability NotRun and isolation Unknown; output each state without universal guarantee.

Run [DB107-12](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-12) and a focused positive/negative check for the module rule: Exercise rollback, conflicting retries and reply loss on capable backends; absence of a backend or receipt capability cannot count as Pass. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
