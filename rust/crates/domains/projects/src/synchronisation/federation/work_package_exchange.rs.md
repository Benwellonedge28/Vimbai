# Ownership

This file owns the proposed `synchronisation::federation::work_package_exchange` boundary under Projects. Exchange versioned agreed package fields only; do not change recipient's live plan.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:2923](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L2923).

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Exchange versioned agreed package fields only; do not change recipient's live plan. The boundary must also enforce retain original operation identity until authoritative terminal outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

**File-specific invariant:** An ordinary office project administrative shared work-package document reference retains sender and intended recipient report metadata and independent acceptance status, not actual transfer or live plan change.

# Integration

```text
Projects offline manifest or authorized federation peer
   ↓
synchronisation::federation::work_package_exchange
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

Acceptance [P05](../../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p05) is **NotRun**. Exercise disconnect after receipt but before Projects decision; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.

**File-specific proposed acceptance (NotRun):** Synthetic office decoration package report P@1 contains proposed recipient note without receipt. Reader reports proposed sharing and acceptance unresolved; no data sent.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-EXECUTION-ACCEPTANCE-114.md#p05`. This is design qualification only; execution and owner acceptance remain NotRun.
