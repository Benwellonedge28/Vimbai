# Ownership

This file owns the proposed `recovery::mod` boundary under Projects. Expose audited recovery actions and mark active state protected until reconciliation passes.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 3028; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Expose audited recovery actions and mark active state protected until reconciliation passes. The boundary must also enforce side-effect-free comparison before activation. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Recovery metadata preserves original operation identity and unknown state until receipt observed. Exact direct child contracts: `baseline_recovery.rs`, `evidence_reconstruction.rs`, `integration_outcome_recovery.rs`, `operation_recovery.rs`, `progress_recovery.rs`, `project_recovery.rs`, `projection_reconstruction.rs`, `recovery_plan.rs`, `resource_assignment_recovery.rs`, `schedule_recovery.rs`, `timesheet_recovery.rs`, `verification.rs`.

# Integration

```text
authorized recovery request and authoritative history
   ↓
recovery::mod
   ↓
Projects activation gate
```

Proposed input: `RecoveryRequest`; result: `ReconciliationResult`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_cut, original_operation_id, validated_outcome; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: OutcomeUnknown / ReconciliationMismatch. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_cut, original_operation_id, validated_outcome. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Operation O1 lacks returned receipt; no fabricated O2 or final outcome.

Acceptance [P07](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p07) is **NotRun**. Exercise restored rows complete but active pointer differs; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
