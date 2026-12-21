# Ownership

This file owns the proposed `risk/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/risk/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1672; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Risk plans, verified mitigation and residual assessment are different states.

# Invariants

Expose operational risk references while leaving qualified model and response authority with Risk. Risk plans, verified mitigation and residual assessment are different states.

Reconciliation rule: Risk planning records retain a mitigation proposal, observed mitigation and owner residual assessment as separately revisioned facts. Explicit child contracts: `contingency_reference.rs`, `contractual_risk_reference.rs`, `cost_risk_reference.rs`, `environmental_risk_reference.rs`, `mitigation_activity.rs`, `project_risk_reference.rs`, `reconciliation.rs`, `residual_risk_reference.rs`, `resource_risk_reference.rs`, `risk_assessment_reference.rs`, `risk_identification.rs`, `risk_owner_reference.rs`, `risk_register_view.rs`, `risk_response_plan.rs`, `risk_trigger.rs`, `schedule_risk_reference.rs`.

# Integration

```text
Risk and authorized project observation owners
   ↓
risk/mod.rs
   ↓
Projects risk coordination
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least AssessmentUnavailable / IncomparableBasis. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `risk_id, scope, assessment_edition, effect_unit, evidence_ref` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific acceptance (NotRun): Given a schedule-delay risk with mitigation plan M and no verified completion, retain M as proposed and residual assessment missing.

See [R10](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r10). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
