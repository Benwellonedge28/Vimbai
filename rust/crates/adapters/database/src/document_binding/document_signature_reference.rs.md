# Ownership

This file owns the planned storage responsibility of `src/document_binding/document_signature_reference.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Store opaque references to separate verification outcomes and exact documented edition; presence is not signature validity.

The pinned baseline does not contain this Rust file.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 2027 for `rust/crates/adapters/database/src/document_binding/document_signature_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Store opaque references to separate verification outcomes and exact documented edition; presence is not signature validity. Intake the applicable `DocumentId, RevisionId, ContentRef, ScopeKey, PolicyRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: An opaque document verification reference retains exact document identity and edition independently of stated verification disposition; presence alone is not signature validity.

# Integration

```text
Accepted Documents revision and content binding
   ↓
Database adapter document_binding/document_signature_reference
   ↓
Qualified record/content store result
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `ContentMismatch, RevisionConflict or HoldUnresolved` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `DocumentId, RevisionId, ContentRef, ScopeKey, PolicyRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two inert document reference descriptors share signature label but differ in document edition and external verification evidence. Keep their own statuses, without actual signature processing or access.

Case trace: [db107-03](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-03).

Run [DB107-03](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-03) and a focused positive/negative check for the module rule: Store opaque references to separate verification outcomes and exact documented edition; presence is not signature validity. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
