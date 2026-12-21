# Ownership

This file owns the proposed `persistence::mod` boundary under Projects. Expose typed storage ports; reject adapters that cannot preserve the command/result transaction boundary.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2729; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Expose typed storage ports; reject adapters that cannot preserve the command/result transaction boundary. The boundary must also enforce decisive compare-and-set and commit visibility. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Project persistence receipt binds exact revision and original operation identity. Exact direct child contracts: `activity_repository.rs`, `baseline_repository.rs`, `change_repository.rs`, `dependency_repository.rs`, `evidence_repository.rs`, `historical_snapshot_contract.rs`, `operation_repository.rs`, `portfolio_repository.rs`, `programme_repository.rs`, `progress_repository.rs`, `project_repository.rs`, `resource_assignment_repository.rs`, `transaction_contract.rs`, `work_package_repository.rs`.

# Integration

```text
validated Projects command
   ↓
persistence::mod
   ↓
Projects persistence adapter and read side
```

Proposed input: `CommandEnvelope`; result: `CommitOutcome`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record expected_revision, committed_revision, operation_id; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: RevisionConflict / OutcomeUnknown. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and expected_revision, committed_revision, operation_id. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Revision R4 proposed after confirmed R3; without receipt R3 remains confirmed.

Acceptance [P01](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p01) is **NotRun**. Exercise after-write premature reply or concurrent expected revision; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
