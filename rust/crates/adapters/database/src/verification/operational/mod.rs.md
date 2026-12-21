# Ownership

This file owns the planned storage responsibility of `src/verification/operational/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Check pinned declared backend capability, recovery mode and observable reachability; live deployment requires actual environment evidence.

The pinned baseline does not contain this Rust file.

[choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) uses PostgreSQL for live deployment when explicitly configured; its health label is not a connection check, and it deliberately refuses to fall back to Neo4j.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 3064; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Check pinned declared backend capability, recovery mode and observable reachability; live deployment requires actual environment evidence. Intake the applicable `ProviderProfile, CaseId, ExpectedCut, ObservedCut, ResultDisposition` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Operational verification facade preserves backup, restoration, migration and replica coverage as separate observations. Direct child contracts: `backend_conformance.rs`, `backup_verification.rs`, `migration_verification.rs`, `replication_verification.rs`, `restoration_verification.rs`.

# Integration

```text
Exact fixture inputs and independent store reads
   ↓
Database adapter verification/operational/mod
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

File-specific proposed acceptance (NotRun): Fixture backup readback pass and restore NotRun; report each grade, not blanket operational readiness.

Run [DB107-12](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-12) and a focused positive/negative check for the module rule: Check pinned declared backend capability, recovery mode and observable reachability; live deployment requires actual environment evidence. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
