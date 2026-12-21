# Ownership

This file owns the proposed `cost_control/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/cost_control/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1428; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Show exact cost and state independently; estimates are not expenses.

# Invariants

Expose operational cost controls and Costing outcome references, not accounting posting or spending approval. Show exact cost and state independently; estimates are not expenses.

Reconciliation rule: Aggregate estimated and owner-qualified cost evidence into separate buckets at the same report cut, without treating an unfunded estimate as an expense. Explicit child contracts: `accrued_cost_reference.rs`, `actual_cost_reference.rs`, `committed_cost_reference.rs`, `cost_allocation_reference.rs`, `cost_forecast_reference.rs`, `cost_variance_reference.rs`, `direct_cost_reference.rs`, `equipment_cost_reference.rs`, `indirect_cost_reference.rs`, `job_reference.rs`, `labour_cost_reference.rs`, `material_cost_reference.rs`, `overhead_reference.rs`, `project_cost_object.rs`, `reconciliation.rs`, `work_package_cost_reference.rs`.

# Integration

```text
Projects resource use and Costing
   ↓
cost_control/mod.rs
   ↓
Projects controlled cost view
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least CostUnverified / AuthorityUnavailable. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `operation_id, currency, source_revision, cost_outcome_ref` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific acceptance (NotRun): Given estimated USD120 and confirmed cost USD80 against the same work item, show both totals labelled separately; no USD40 expense is created.

See [R03](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r03). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
