# Ownership

This file owns the proposed `estimation/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/estimation/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1164; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Retain exact units and distinguish forecasts from approved plans.

# Invariants

Expose estimates and proposal provenance while delegating qualified arithmetic to Calculations. Retain exact units and distinguish forecasts from approved plans.

Reconciliation rule: Estimate inputs must carry quantity, unit, method and assumption revision; revision of an estimate does not alter its prior evidence. Explicit child contracts: `analogous_estimation.rs`, `bottom_up_estimation.rs`, `cost_estimate_reference.rs`, `duration_estimate.rs`, `effort_estimate.rs`, `estimate.rs`, `estimate_assumption.rs`, `estimate_confidence.rs`, `estimate_reconciliation.rs`, `estimate_revision.rs`, `estimate_validation.rs`, `expert_estimate.rs`, `historical_reference.rs`, `parametric_estimation.rs`, `quantity_estimate.rs`, `resource_estimate.rs`, `three_point_estimation.rs`.

# Integration

```text
typed work inputs and declared estimate method
   ↓
estimation/mod.rs
   ↓
Projects planning services
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least InvalidEstimate / IncomparableBasis. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `estimate_id, edition, method, assumptions, typed_value` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific acceptance (NotRun): Given estimate E1 of 3 hours at USD10 and E2 of 4 hours at USD10, show USD30 and USD40 under their distinct revisions, neither an approved expenditure.

See [R06](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r06). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
