# Ownership

This file owns the planned storage responsibility of `src/records/deletion/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Route soft deletion, tombstone and eventual authorized final disposal by explicit policy with stable receipts.

The pinned baseline does not contain this Rust file.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:962](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L962).

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Route soft deletion, tombstone and eventual authorized final disposal by explicit policy with stable receipts. Intake the applicable `RecordKey, SchemaRevision, ExpectedRevision, QueryCut, OperationId` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

**File-specific invariant:** Expose exactly these owner-local direct contracts: deletion_request.rs, deletion_eligibility.rs, tombstone.rs, soft_delete.rs, physical_delete.rs, deletion_receipt.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `deletion_eligibility.rs.md`, `deletion_receipt.rs.md`, `deletion_request.rs.md`, `physical_delete.rs.md`, `soft_delete.rs.md`, `tombstone.rs.md`.

# Integration

```text
Authorized scoped business record command
   ↓
Database adapter records/deletion/mod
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

Run [DB107-06](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-06) and a focused positive/negative check for the module rule: Route soft deletion, tombstone and eventual authorized final disposal by explicit policy with stable receipts. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/records/deletion declares all 6 direct contracts except deletion_receipt.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-06`. This is design qualification only; execution and owner acceptance remain NotRun.
