# Ownership

This file owns the planned storage responsibility of `src/schema/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Bind versioned storage schema to backend genuine capabilities while retaining legacy data semantics.

The pinned baseline does not contain this Rust file.

[choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) uses PostgreSQL for live deployment when explicitly configured; its health label is not a connection check, and it deliberately refuses to fall back to Neo4j.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1254; design only, not implementation or execution evidence.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Bind versioned storage schema to backend genuine capabilities while retaining legacy data semantics. Intake the applicable `SchemaId, SchemaRevision, FieldId, BackendProfile, CompatibilityDecision` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Schema declaration, provider compatibility and observed schema revision are distinct qualified records. Exact direct child contracts: `columns/mod.rs`, `compatibility/mod.rs`, `constraints/mod.rs`, `schema_definition.rs`, `schema_identity.rs`, `schema_registry.rs`, `schema_revision.rs`, `schema_validation.rs`, `tables/mod.rs`.

# Integration

```text
Approved kind, constraint and schema epoch
   ↓
Database adapter schema/mod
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

File-specific proposed acceptance (NotRun): Declared Invoice schema v3 requires exact decimal amount; observed provider descriptor v2 lacks required precision, therefore v3 is not qualified.

Run [DB107-08](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-08) and a focused positive/negative check for the module rule: Bind versioned storage schema to backend genuine capabilities while retaining legacy data semantics. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
