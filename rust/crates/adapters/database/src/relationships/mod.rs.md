# Ownership

This file owns the planned storage responsibility of `src/relationships/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Expose versioned generic edge persistence without owning domain relationship meaning, visibility or lock traversal choices.

The pinned baseline does not contain this Rust file.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1036; design only, not implementation or execution evidence.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Expose versioned generic edge persistence without owning domain relationship meaning, visibility or lock traversal choices. Intake the applicable `ScopeKey, EdgeKey, FromRevision, ToRevision, TraversalCut` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Persist separately identified versioned relationship records, without inferring domain-wide meaning from common endpoints. Exact direct child contracts: `integrity/mod.rs`, `operations/mod.rs`, `relationship.rs`, `relationship_key.rs`, `relationship_kind.rs`, `relationship_metadata.rs`, `relationship_revision.rs`, `relationship_scope.rs`, `traversal/mod.rs`.

# Integration

```text
Authorized endpoint evidence and edge command
   ↓
Database adapter relationships/mod
   ↓
Scoped relationship view or stored edge receipt
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `OrphanEndpoint, ScopeMismatch or CursorExpired` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `ScopeKey, EdgeKey, FromRevision, ToRevision, TraversalCut`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two link records L1 and L2 share endpoints P and Q but hold distinct descriptors; query retains both IDs and versions.

Run [DB107-07](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-07) and a focused positive/negative check for the module rule: Expose versioned generic edge persistence without owning domain relationship meaning, visibility or lock traversal choices. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
