<!-- Projects legacy document reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `migration::legacy_document_reference` boundary under Projects. Carry scoped document ID, edition and access lineage without importing hidden bytes.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Apply this local rule: Carry scoped document ID, edition and access lineage without importing hidden bytes. The boundary must also enforce preserve stable lineage and verify referential identity. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
verified legacy cut and operator-approved plan
   ↓
Projects legacy document reference contract
   ↓
Projects activation gate
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_cut, mapping_revision, source_id, target_id; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: MappingConflict / CutoverBlocked. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_cut, mapping_revision, source_id, target_id. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Import identical display labels with two scoped source IDs, then introduce an incorrect dependency target while counts remain equal. Preserve identities separately and block activation until the edge crosswalk reconciles. Verify the legacy document reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
