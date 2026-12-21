# Ownership

This file owns the proposed `concurrency::mod` boundary under Projects. Define native storage-backed concurrency contracts; a single worker is not a correctness assumption.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2963; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Define native storage-backed concurrency contracts; a single worker is not a correctness assumption. The boundary must also enforce durable comparison under contention. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Concurrent proposal summaries retain base project revision and individual observed outcomes. Exact direct child contracts: `aggregate_revision.rs`, `concurrent_assignment.rs`, `concurrent_baseline.rs`, `concurrent_change.rs`, `concurrent_closure.rs`, `concurrent_planning.rs`, `concurrent_progress.rs`, `concurrent_scheduling.rs`, `concurrent_timesheet.rs`, `conflict_detection.rs`, `idempotency_contract.rs`, `optimistic_concurrency.rs`, `reconciliation.rs`.

# Integration

```text
Projects application and parallel workers
   ↓
concurrency::mod
   ↓
authoritative commit port
```

Proposed input: `RevisionedOperation`; result: `ConditionalOutcome`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record aggregate_id, expected_revision, operation_id; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: RevisionConflict / Busy. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and aggregate_id, expected_revision, operation_id. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Two candidate edits share revision R1; record one accepted and one unresolved without replacing unresolved status.

Acceptance [P06](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p06) is **NotRun**. Exercise two workers released through one barrier against one revision; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
