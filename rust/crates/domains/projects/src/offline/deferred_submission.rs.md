# Ownership

This file owns the proposed `offline::deferred_submission` boundary under Projects. Keep an immutable replay envelope until terminal result is reconciled, including after transport acknowledgement.

Exact repository placement verified against pinned master line 2878; planned design only, not implementation evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Keep an immutable replay envelope until terminal result is reconciled, including after transport acknowledgement. The boundary must also enforce provisional local evidence only. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Keep original project draft identity and revision separate from uploaded or owner-accepted state.

# Integration

```text
authorized local workspace
   ↓
offline::deferred_submission
   ↓
Projects reconnect queue
```

Proposed input: `LocalDraftCommand`; result: `LocalProvisionalRecord`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record device_operation_id, local_revision, source_revision; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: FreshnessUnknown / Deferred. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and device_operation_id, local_revision, source_revision. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): An office remodel draft is stored offline and later sync response is absent; show pending original draft rather than creating another.

Acceptance [P05](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p05) is **NotRun**. Exercise policy changes between local save and reconnect; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
