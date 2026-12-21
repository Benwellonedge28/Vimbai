<!-- Projects classification reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `privacy::classification_reference` boundary under Projects. Use governing classification edition and restrictive handling for an unclassified protected field.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Apply this local rule: Use governing classification edition and restrictive handling for an unclassified protected field. The boundary must also enforce intersect permissions with field and destination policy. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
scoped Projects use or disclosure request
   ↓
Projects classification reference contract
   ↓
authorized evidence or export destination
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record classification_ref, purpose, field_scope, destination_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: DisclosureDenied / AuthorityUnavailable. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and classification_ref, purpose, field_scope, destination_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Replay a decision for revision A against revision B and attempt an export with one unauthorized nested field. Neither approval reuse nor disallowed disclosure succeeds; default diagnostics contain no restricted value. Verify the classification reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
