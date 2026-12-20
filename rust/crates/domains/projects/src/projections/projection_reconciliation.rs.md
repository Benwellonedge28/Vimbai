<!-- Projects projection reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `projections::projection_reconciliation` boundary under Projects. Compare source identities and exact facts at identical watermarks; equal counts alone cannot authorize publishing.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Apply this local rule: Compare source identities and exact facts at identical watermarks; equal counts alone cannot authorize publishing. The boundary must also enforce complete source watermarks and restrictive joins. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
verified Projects revision stream
   ↓
Projects projection reconciliation contract
   ↓
authorized Projects read client
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; paginate stable snapshot results through an opaque continuation.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_cut, rule_version, coverage; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: IncompleteSource / IncompatibleBasis. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_cut, rule_version, coverage. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Replace one progress source with a different scoped ID but keep count and total. Reconciliation blocks activation. Observed 9 and accepted 7 remain separately visible. Verify the projection reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
