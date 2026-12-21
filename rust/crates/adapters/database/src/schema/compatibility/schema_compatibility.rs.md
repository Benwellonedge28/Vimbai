<!-- Adapters/Database schema compatibility contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/schema/compatibility/schema_compatibility.rs`, identified in the Database design. Compare old and new read/write behavior including coexistence and unchanged precision; schema creation success alone is insufficient. The pinned baseline does not contain this Rust file.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Compare old and new read/write behavior including coexistence and unchanged precision; schema creation success alone is insufficient. Intake the applicable `SchemaId, SchemaRevision, FieldId, BackendProfile, CompatibilityDecision` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Approved kind, constraint and schema epoch
   ↓
Adapters/Database schema compatibility contract
   ↓
Backend mapping or blocked migration
~~~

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

**Proposed; NotRun.** **Schema / NotRun.** Migrate a field with absent, explicit null, zero and high-precision nonzero values; require an exact round trip, valid scope constraints and negative writes on each advertised provider. Verify the schema compatibility result tracks its own scoped evidence; an unavailable owner result stays unresolved.
