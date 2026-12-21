<!-- Adapters/Database document attachment binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/document_binding/document_attachment_binding.rs`, identified in the Database design. Bind accepted content identity and document revision before attachment activation; unattached staged blob remains collectible only after permitted checks. The pinned baseline does not contain this Rust file.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Bind accepted content identity and document revision before attachment activation; unattached staged blob remains collectible only after permitted checks. Intake the applicable `DocumentId, RevisionId, ContentRef, ScopeKey, PolicyRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Accepted Documents revision and content binding
   ↓
Adapters/Database document attachment binding contract
   ↓
Qualified record/content store result
~~~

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

**Proposed; NotRun.** **Document Binding / NotRun.** Keep an accepted edition pointing to its original bytes when a later edition is staged. Mutating a staged attachment without changing its advertised length must fail finalization and leave the prior edition intact. Verify the document attachment binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
