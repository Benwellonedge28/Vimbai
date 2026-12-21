<!-- Book export binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/book_binding/book_export_binding.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Export authorized scope and stable component IDs without importing user grants or secret material by default. The pinned baseline does not contain this Rust file. The pinned owner design declares `src/book_binding/book_export_binding.rs` at line 2053.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Book export binding carries exact scoped object identities and export edition, independent of current access or delivery state. Export authorized scope and stable component IDs without importing user grants or secret material by default. Intake the applicable `BookId, ScopeKey, ComponentId, GenerationId, AuthorityRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Books policy and component inventory
   ↓
Book export binding
   ↓
Books storage receipt or staged snapshot
~~~

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `WrongBook, MissingComponent or ActivationNotAuthorized` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `BookId, ScopeKey, ComponentId, GenerationId, AuthorityRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

**Proposed; NotRun.** Archived integration scenario: Book Binding  /  NotRun. Import a Company Book using an existing Personal Book display name and conflicting component ID. Do not combine scopes or copy grants; stage only when all ID mappings and fresh Books authority qualify. Isolated module check: Export one harmless fixture Book at cut C1 while a second Book with same title exists. Output C1 and only exact Book A rows, with delivery unknown.
