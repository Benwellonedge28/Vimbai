# Ownership

This file owns the proposed `synchronisation::authority_revalidation` boundary under Projects. Recheck actor, operation, scope and policy revision immediately before authoritative application.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:2916](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L2916).

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Recheck actor, operation, scope and policy revision immediately before authoritative application. The boundary must also enforce retain original operation identity until authoritative terminal outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

**File-specific invariant:** An externally supplied administrative review-version document is separate from offline capture and original work-request metadata; the reader does not reauthorize or sync effects.

# Integration

```text
Projects offline manifest or authorized federation peer
   ↓
synchronisation::authority_revalidation
   ↓
Projects command owner or reconciliation client
```

Proposed input: `ReplicationEnvelope`; result: `ReplicationOutcome`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record operation_id, expected_revision, dependency_ids, authority_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: Conflict / OutcomeUnknown. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and operation_id, expected_revision, dependency_ids, authority_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

Acceptance [P05](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p05) is **NotRun**. Exercise disconnect after receipt but before Projects decision; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.

**File-specific proposed acceptance (NotRun):** Synthetic office renovation offline note P@1 references historical review A; current P@2 no matching review. Reader preserves original capture and current unresolved, no synchronization.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-EXECUTION-ACCEPTANCE-114.md#p05`. This is design qualification only; execution and owner acceptance remain NotRun.
