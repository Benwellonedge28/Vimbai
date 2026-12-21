# Ownership

This file owns the proposed `projections::mod` boundary under Projects. Publish derived read models with freshness and reconciliation state; do not expose mutation ports.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2800; design only, not implementation or execution evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Publish derived read models with freshness and reconciliation state; do not expose mutation ports. The boundary must also enforce complete source watermarks and restrictive joins. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: Projection results carry input cut and explicit projected kind independent of actuals. Exact direct child contracts: `budget_reference_view.rs`, `cost_reference_view.rs`, `critical_path_view.rs`, `dependency_network_view.rs`, `earned_value_view.rs`, `forecast_view.rs`, `gantt_view.rs`, `kanban_view.rs`, `milestone_view.rs`, `physical_progress_view.rs`, `portfolio_view.rs`, `programme_view.rs`, `project_dashboard_view.rs`, `project_register_view.rs`, `projection_reconciliation.rs`, `resource_capacity_view.rs`, `risk_reference_view.rs`.

# Integration

```text
verified Projects revision stream
   ↓
projections::mod
   ↓
authorized Projects read client
```

Proposed input: `ProjectionInput`; result: `VersionedReadModel`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; paginate stable snapshot results through an opaque continuation.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_cut, rule_version, coverage; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: IncompleteSource / IncompatibleBasis. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_cut, rule_version, coverage. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Projection 10 and actual 9 remain distinct observations with independent provenance.

Acceptance [P03](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p03) is **NotRun**. Exercise same counts with one source ID substituted; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
