<!-- Adapters/Database write receipt contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/records/write/write_receipt.rs`, identified in the Database design. Emit committed revision receipt only after durable store evidence matches original operation and payload; lost reply leaves outcome unresolved pending lookup. The pinned baseline does not contain this Rust file.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Emit committed revision receipt only after durable store evidence matches original operation and payload; lost reply leaves outcome unresolved pending lookup. Intake the applicable `RecordKey, SchemaRevision, ExpectedRevision, QueryCut, OperationId` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Authorized scoped business record command
   ↓
Adapters/Database write receipt contract
   ↓
Scoped record adapter or caller receipt
~~~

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

**Proposed; NotRun.** **Records / NotRun.** Run two updates against expected revision 4; exactly one advances to 5. A retry using the same accepted effect ID returns its original receipt; cross-Book identical local IDs are independent. Verify the write receipt result tracks its own scoped evidence; an unavailable owner result stays unresolved.
