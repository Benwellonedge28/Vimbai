<!-- Adapters/Database uniqueness validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned storage responsibility of `src/relationships/integrity/uniqueness_validation.rs`, identified in the Database design. Enforce uniqueness by declared directed or undirected identity rule and discriminator; reverse symmetric edges collapse only when configured. The pinned baseline does not contain this Rust file.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Enforce uniqueness by declared directed or undirected identity rule and discriminator; reverse symmetric edges collapse only when configured. Intake the applicable `ScopeKey, EdgeKey, FromRevision, ToRevision, TraversalCut` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

# Integration

~~~text
Authorized endpoint evidence and edge command
   ↓
Adapters/Database uniqueness validation contract
   ↓
Scoped relationship view or stored edge receipt
~~~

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

**Proposed; NotRun.** **Relationships / NotRun.** Query a cyclic graph with limits and resume from its saved frontier. A revoked endpoint grant invalidates resumed visibility. A re-linked edge with the same total count cannot satisfy the original restore manifest. Verify the uniqueness validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
