# Ownership

This file owns the proposed `scenarios::mod` contract within Projects: Expose simulation isolation, candidate review and explicitly authorized promotion.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 1922; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose simulation isolation, candidate review and explicitly authorized promotion. For this family, evaluate candidates without side effects; advancement needs current command authority. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Scenario comparison remains separate from observed performance using exact input snapshots. Exact direct child contracts: `baseline_reference.rs`, `cost_scenario_reference.rs`, `funding_scenario_reference.rs`, `procurement_scenario.rs`, `resource_scenario.rs`, `risk_scenario_reference.rs`, `scenario.rs`, `scenario_assumption.rs`, `scenario_comparison.rs`, `scenario_promotion.rs`, `scenario_revision.rs`, `scenario_selection.rs`, `schedule_scenario.rs`, `sensitivity_reference.rs`.

# Integration

```text
pinned baseline and isolated proposed changes
   ↓
scenarios::mod
   ↓
reviewers and Projects change intake
```

Proposed input: `ScenarioDraft`; result: `ScenarioEditionOrChangeProposal`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Use bounded batches with stable request identity and backpressure. Resuming an admitted request must not create another external effect.

# Determinism

Record exact inputs, approved arithmetic/rounding policy, cutoff and method edition. Changing assumptions yields a new result, never a rewrite of old facts.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including StalePromotion / InvalidAssumption. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: scenario_id, scenario_revision, source_revision, assumption_ids. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Scenario S1 projects 30, confirmed observation O1 20; no scenario mutation to actual view.

Acceptance [M03](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m03) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
