# Ownership

This file owns the planned storage responsibility of `src/records/validation/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Compose field, scope, identity and revision checks before any mutation; return stable violation shape.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 979; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Compose field, scope, identity and revision checks before any mutation; return stable violation shape. Intake the applicable `RecordKey, SchemaRevision, ExpectedRevision, QueryCut, OperationId` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Validation must distinguish schema incompatibility from valid data that is not yet persisted. Direct child contracts: `identity_validation.rs`, `record_integrity.rs`, `revision_validation.rs`, `schema_validation_binding.rs`, `scope_validation.rs`.

# Integration

```text
Authorized scoped business record command
   ↓
Database adapter records/validation/mod
   ↓
Scoped record adapter or caller receipt
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `ScopeMismatch, RevisionConflict or CapabilityUnavailable` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `RecordKey, SchemaRevision, ExpectedRevision, QueryCut, OperationId`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Record A conforms but uncommitted, record B wrong type; expect distinct valid-pending and invalid states.

Run [DB107-06](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-06) and a focused positive/negative check for the module rule: Compose field, scope, identity and revision checks before any mutation; return stable violation shape. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
