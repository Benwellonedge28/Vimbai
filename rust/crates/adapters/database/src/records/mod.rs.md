# Ownership

This file owns the planned storage responsibility of `src/records/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Keep generic persistence distinct from domain ownership and expose scoped reads/writes with explicit evidence capabilities.

The pinned baseline does not contain this Rust file.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:930](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L930).

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Keep generic persistence distinct from domain ownership and expose scoped reads/writes with explicit evidence capabilities. Intake the applicable `RecordKey, SchemaRevision, ExpectedRevision, QueryCut, OperationId` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

**File-specific invariant:** Expose exactly these owner-local direct contracts: record.rs, record_kind.rs, record_key.rs, record_scope.rs, record_metadata.rs, record_revision.rs, record_registry.rs, record_schema_binding.rs, read/mod.rs, write/mod.rs, deletion/mod.rs, batch/mod.rs, validation/mod.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `batch/mod.rs.md`, `deletion/mod.rs.md`, `read/mod.rs.md`, `record.rs.md`, `record_key.rs.md`, `record_kind.rs.md`, `record_metadata.rs.md`, `record_registry.rs.md`, `record_revision.rs.md`, `record_schema_binding.rs.md`, `record_scope.rs.md`, `validation/mod.rs.md`, `write/mod.rs.md`.

# Integration

```text
Authorized scoped business record command
   ↓
Database adapter records/mod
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

Run [DB107-06](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-06) and a focused positive/negative check for the module rule: Keep generic persistence distinct from domain ownership and expose scoped reads/writes with explicit evidence capabilities. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/records declares all 13 direct contracts except validation/mod.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-06`. This is design qualification only; execution and owner acceptance remain NotRun.
