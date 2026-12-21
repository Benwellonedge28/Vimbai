# Ownership

This file owns the proposed `events::mod` boundary under Projects. Export the catalogue of Projects events and leave transport delivery to Events.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2828; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Export the catalogue of Projects events and leave transport delivery to Events. The boundary must also enforce one occurrence per committed transition. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Project event catalog separates original owner event identity and effect receipt. Exact direct child contracts: `activity_completed.rs`, `activity_created.rs`, `activity_started.rs`, `baseline_approved.rs`, `benefit_measured.rs`, `change_approved.rs`, `change_requested.rs`, `commissioning_completed.rs`, `deliverable_accepted.rs`, `event_contract.rs`, `handover_completed.rs`, `issue_reported.rs`, `milestone_completed.rs`, `progress_recorded.rs`, `project_authorised.rs`, `project_closed.rs`, `project_proposed.rs`, `project_registered.rs`, `project_resumed.rs`, `project_suspended.rs`, `resource_assigned.rs`, `resource_released.rs`, `scope_approved.rs`, `timesheet_approved.rs`.

# Integration

```text
committed Projects operation + outbox
   ↓
events::mod
   ↓
Events transport and idempotent consumer
```

Proposed input: `CommittedOperation`; result: `ProjectEvent`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record occurrence_id, source_revision, event_version; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: EventNotCommitted / UnsupportedVersion. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and occurrence_id, source_revision, event_version. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Event E1 is registered but no owner completion receipt; show event only.

Acceptance [P04](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p04) is **NotRun**. Exercise worker crash after send and before delivery checkpoint; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
