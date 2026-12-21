# Ownership

This file owns the proposed `queries::mod` boundary under Projects. Export authorized read shapes and reject accidental command APIs at the query boundary.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2776; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Export authorized read shapes and reject accidental command APIs at the query boundary. The boundary must also enforce stable scoped ordering at one snapshot. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Owner-scoped read projection distinguishes empty verified result from an unexecuted query. Exact direct child contracts: `activity_query.rs`, `change_query.rs`, `evidence_query.rs`, `filters.rs`, `historical_query.rs`, `issue_query.rs`, `milestone_query.rs`, `pagination.rs`, `portfolio_query.rs`, `programme_query.rs`, `progress_query.rs`, `project_query.rs`, `query_context.rs`, `resource_query.rs`, `schedule_query.rs`, `sorting.rs`, `work_breakdown_query.rs`.

# Integration

```text
authorized query entry
   ↓
queries::mod
   ↓
Projects client or read model
```

Proposed input: `QueryContext`; result: `QueryPage`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; paginate stable snapshot results through an opaque continuation.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record authorization_scope, source_cut, cursor; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: InvalidCursor / SnapshotUnavailable. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and authorization_scope, source_cut, cursor. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic query receipts report empty executed and unavailable; expect distinct statuses.

Acceptance [P02](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p02) is **NotRun**. Exercise equal sort values spanning two pages at a pinned cut; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
