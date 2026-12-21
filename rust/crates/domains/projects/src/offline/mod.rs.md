# Ownership

This file owns the proposed `offline::mod` boundary under Projects. Expose local draft and capture APIs with provisional status distinct from network submission.

Exact repository placement verified against pinned master line 2865; planned design only, not implementation evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Expose local draft and capture APIs with provisional status distinct from network submission. The boundary must also enforce provisional local evidence only. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Expose only the pinned direct administrative child contracts offline_profile.rs, offline_capabilities.rs, local_project_reference.rs, local_work_package.rs, local_activity.rs, local_schedule_snapshot.rs, local_progress_record.rs, local_timesheet.rs, local_inspection_evidence.rs, local_document_reference.rs, cached_authority_reference.rs, deferred_verification.rs, deferred_submission.rs, freshness_requirements.rs, reconnect_reconciliation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
authorized local workspace
   ↓
offline::mod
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

File-specific proposed acceptance (NotRun): For projects offline load exactly 15 registered child descriptors from the approved catalogue; withhold reconnect_reconciliation.rs and observe incomplete closure, no owner write or confirmed operation.

Acceptance [P05](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p05) is **NotRun**. Exercise policy changes between local save and reconnect; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
