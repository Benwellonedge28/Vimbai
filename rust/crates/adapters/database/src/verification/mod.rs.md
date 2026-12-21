# Ownership

This file owns the planned storage responsibility of `src/verification/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Run structural, transactional, operational and financial qualification independently and classify NotRun separately from Pass.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 3035; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Run structural, transactional, operational and financial qualification independently and classify NotRun separately from Pass. Intake the applicable `ProviderProfile, CaseId, ExpectedCut, ObservedCut, ResultDisposition` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: The complete verification catalogue retains structural, financial, transactional and operational grades independently of any displayed overall label. Direct child contracts: `financial/mod.rs`, `operational/mod.rs`, `structural/mod.rs`, `transactional/mod.rs`, `verification_checkpoint.rs`, `verification_context.rs`, `verification_result.rs`.

# Integration

```text
Exact fixture inputs and independent store reads
   ↓
Database adapter verification/mod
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

File-specific proposed acceptance (NotRun): Fake structural Pass and financial NotRun remain separate, no blanket verified database.

Run [DB107-12](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-12) and a focused positive/negative check for the module rule: Run structural, transactional, operational and financial qualification independently and classify NotRun separately from Pass. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
