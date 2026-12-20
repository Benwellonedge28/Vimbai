<!-- Projects issue tracking reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `interoperability::external_systems::issue_tracking_reference` boundary under Projects. Bind external issue status to its source edition; it is only a reference until authorized mapping.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Apply this local rule: Bind external issue status to its source edition; it is only a reference until authorized mapping. The boundary must also enforce explicit loss and source identity preservation. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
versioned external source or authorized local cut
   ↓
Projects issue tracking reference
   ↓
Projects intake or approved exchange destination
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_namespace, schema_version, mapping_revision, record_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: UnsupportedMapping / IncompleteEvidence. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_namespace, schema_version, mapping_revision, record_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Import identical display labels with two scoped source IDs, then introduce an incorrect dependency target while counts remain equal. Preserve identities separately and block activation until the edge crosswalk reconciles. Separately verify this issue tracking reference read model reports unavailable rather than making an unqualified owner result appear complete.
