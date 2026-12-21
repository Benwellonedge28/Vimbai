# Ownership

This file owns the proposed `resilience::retry_contract` boundary under Projects. Retry only transient no-write outcomes automatically; ambiguous writes follow lookup protocol.

Exact repository placement verified against pinned master line 3013; planned design only, not implementation evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Retry only transient no-write outcomes automatically; ambiguous writes follow lookup protocol. The boundary must also enforce distinguish proven no-effect from unknown outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Track original project operation key and exact revision; a lost response is not proof of failure.

# Integration

```text
interrupted Projects workflow
   ↓
resilience::retry_contract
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

File-specific proposed acceptance (NotRun): An office remodel status submission has missing acknowledgment; original ID stays unresolved, no replacement operation created.

Acceptance [P07](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p07) is **NotRun**. Exercise process stop after durable write but before acknowledgement; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
