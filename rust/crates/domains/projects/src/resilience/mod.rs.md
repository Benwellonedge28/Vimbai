# Ownership

This file owns the proposed `resilience::mod` boundary under Projects. Expose failure outcomes without swallowing blocked, retryable or uncertain states.

Exact repository placement verified against pinned master line 3002; planned design only, not implementation evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Expose failure outcomes without swallowing blocked, retryable or uncertain states. The boundary must also enforce distinguish proven no-effect from unknown outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Expose only the pinned direct administrative child contracts failure_classification.rs, dependency_failure.rs, interrupted_planning.rs, interrupted_scheduling.rs, interrupted_assignment.rs, interrupted_progress.rs, interrupted_change.rs, interrupted_handover.rs, indeterminate_outcome.rs, degraded_operation.rs, retry_contract.rs, compensation_request.rs, failure_isolation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
interrupted Projects workflow
   ↓
resilience::mod
   ↓
retry or recovery coordinator
```

Proposed input: `ObservedFailure`; result: `FailureDisposition`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record operation_id, stage, owner, outcome_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: DependencyUnavailable / OutcomeUnknown. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and operation_id, stage, owner, outcome_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): For projects resilience load exactly 13 registered child descriptors from the approved catalogue; withhold failure_isolation.rs and observe incomplete closure, no owner write or confirmed operation.

Acceptance [P07](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p07) is **NotRun**. Exercise process stop after durable write but before acknowledgement; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
