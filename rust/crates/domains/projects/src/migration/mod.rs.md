# Ownership

This file owns the proposed `migration::mod` boundary under Projects. Expose migration planning, validation and cutover evidence without making migration an ordinary command.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 3197; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Expose migration planning, validation and cutover evidence without making migration an ordinary command. The boundary must also enforce preserve stable lineage and verify referential identity. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Migration map retains original project identifier and exact relationship provenance. Exact direct child contracts: `duplicate_detection.rs`, `extraction_reference.rs`, `historical_preservation.rs`, `legacy_activity_mapping.rs`, `legacy_baseline_mapping.rs`, `legacy_cost_reference.rs`, `legacy_dependency_mapping.rs`, `legacy_document_reference.rs`, `legacy_progress_mapping.rs`, `legacy_project_reference.rs`, `legacy_resource_mapping.rs`, `legacy_schedule_mapping.rs`, `migration_plan.rs`, `migration_validation.rs`, `paper_project_reference.rs`, `reconciliation.rs`.

# Integration

```text
verified legacy cut and operator-approved plan
   ↓
migration::mod
   ↓
Projects activation gate
```

Proposed input: `MigrationCandidate`; result: `CutoverEvidence`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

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

File-specific proposed acceptance (NotRun): Two legacy projects with matching name remain separate target records.

Acceptance [P09](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p09) is **NotRun**. Exercise row counts match but dependency points at wrong target; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
