# Ownership

This file owns the planned storage responsibility of `src/schema/columns/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Compose field definitions, mapping and validation for approved schema revisions without backend-specific semantics leaking into domain types.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1269; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Compose field definitions, mapping and validation for approved schema revisions without backend-specific semantics leaking into domain types. Intake the applicable `SchemaId, SchemaRevision, FieldId, BackendProfile, CompatibilityDecision` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Column descriptors preserve type, nullability and presence semantics with exact schema revision. Direct child contracts: `column_definition.rs`, `column_type.rs`, `column_validation.rs`, `indexed_property.rs`, `property_mapping.rs`.

# Integration

```text
Approved kind, constraint and schema epoch
   ↓
Database adapter schema/columns/mod
   ↓
Backend mapping or blocked migration
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `UnsupportedType, ScopeViolation or LossyMapping` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `SchemaId, SchemaRevision, FieldId, BackendProfile, CompatibilityDecision`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two versions of amount have different nullable flags; expect explicit difference.

Run [DB107-08](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-08) and a focused positive/negative check for the module rule: Compose field definitions, mapping and validation for approved schema revisions without backend-specific semantics leaking into domain types. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
