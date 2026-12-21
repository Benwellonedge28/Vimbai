# Ownership

This file owns the proposed `interoperability::construction::mod` boundary under Projects. Expose construction model links without taking ownership of geometry or source files.

Exact repository placement verified against pinned master line 3148; planned design only, not implementation evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Expose construction model links without taking ownership of geometry or source files. The boundary must also enforce explicit loss and source identity preservation. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Retain independent external model, issue and quantity mapping references with their source editions; identical display labels do not imply identical external records. Exact direct child interfaces: ifc_reference.rs, bim_reference.rs, bcf_reference.rs, quantity_mapping.rs.

# Integration

```text
versioned external source or authorized local cut
   ↓
interoperability::construction::mod
   ↓
Projects intake or approved exchange destination
```

Proposed input: `ExchangeRequest`; result: `MappedCandidateOrExport`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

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

File-specific proposed acceptance (NotRun): Two classroom furniture schedule descriptions share a label but point to different external model revisions; preserve both and do not modify either source file.

Acceptance [P09](../../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p09) is **NotRun**. Exercise duplicate labels with conflicting stable external IDs; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
