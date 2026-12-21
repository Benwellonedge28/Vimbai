<!-- Projects work breakdown query contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `queries::work_breakdown_query` boundary under Projects. Traverse parent links in one pinned edition and report unreachable branches as incomplete.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no external dispatch, physical control, or financial effect.

# Invariants

Apply this local rule: Traverse parent links in one pinned edition and report unreachable branches as incomplete. The boundary must also enforce stable scoped ordering at one snapshot. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
authorized query entry
   ↓
Projects work breakdown query contract
   ↓
Projects client or read model
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; paginate stable snapshot results through an opaque continuation.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record authorization_scope, source_cut, cursor; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: InvalidCursor / SnapshotUnavailable. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and authorization_scope, source_cut, cursor. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Two rows tie at a page boundary. Insert a newer row between requests. Continuation over the original cut returns every original authorized row once; same token under a different scope is rejected. Verify the work breakdown query result tracks its own scoped evidence; an unavailable owner result stays unresolved.
