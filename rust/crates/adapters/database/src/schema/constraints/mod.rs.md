# Ownership

This file owns the planned storage responsibility of `src/schema/constraints/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Expose constraints and native capability checks without defining domain-level eligibility or creating unsafe defaults.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1277; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Expose constraints and native capability checks without defining domain-level eligibility or creating unsafe defaults. Intake the applicable `SchemaId, SchemaRevision, FieldId, BackendProfile, CompatibilityDecision` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Constraint metadata includes version and observed verification status independently. Direct child contracts: `check_constraint.rs`, `constraint_verification.rs`, `foreign_key.rs`, `nullability.rs`, `primary_key.rs`, `scope_constraint.rs`, `uniqueness.rs`.

# Integration

```text
Approved kind, constraint and schema epoch
   ↓
Database adapter schema/constraints/mod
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

File-specific proposed acceptance (NotRun): Constraint C2 defined but not checked; expect definition present, verification NotRun.

Run [DB107-08](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-08) and a focused positive/negative check for the module rule: Expose constraints and native capability checks without defining domain-level eligibility or creating unsafe defaults. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
