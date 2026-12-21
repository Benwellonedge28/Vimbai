# Ownership

This file owns the intelligence module surface contract for Workflow `intelligence`. The planned target `src/intelligence/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 1735.


Exact planned placement: [pinned master](../../WORKFLOW-DESIGN.md) at source line 1735; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `anomaly_signal.rs`, `bottleneck_signal.rs`, `human_confirmation.rs`, `intelligence_context.rs`, `participant_recommendation.rs`, `process_improvement_suggestion.rs`, `process_suggestion.rs`, `recommendation_binding.rs`, `recommendation_evidence.rs`, `recommendation_explanation.rs`, `routing_recommendation.rs`, `task_prioritisation_binding.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The intelligence facade exposes suggestion, explanation and historical annotation records independently; no recommendation constitutes an assignment or workflow transition.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
intelligence module surface
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible intelligence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Review task T with suggestion S and explanation E but no accepted assignment record. Return S and E as advisory, and preserve original task status.

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
