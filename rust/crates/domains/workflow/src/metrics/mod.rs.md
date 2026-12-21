# Ownership

This file owns the metrics module surface contract for Workflow `metrics`. The planned target `src/metrics/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2371.

Exact planned location: [pinned master](../../WORKFLOW-DESIGN.md) line 2356; design only, not implementation or execution evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `analytics_binding.rs`, `bottleneck_evidence.rs`, `compensation_count.rs`, `completion_count.rs`, `deadline_breach.rs`, `execution_duration.rs`, `failure_count.rs`, `intelligence_binding.rs`, `metrics_provider.rs`, `process_conformance_facts.rs`, `process_trace.rs`, `process_variant.rs`, `queue_age_binding.rs`, `rejection_count.rs`, `retry_count.rs`, `rework_evidence.rs`, `task_duration.rs`, `transition_frequency.rs`, `waiting_duration.rs`, `workflow_metrics.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Metric composition distinguishes observed sample counts from not-run reports and doesn't infer qualification from equal totals. Exact direct child contracts: `compensation_count.rs`, `completion_count.rs`, `deadline_breach.rs`, `execution_duration.rs`, `failure_count.rs`, `metrics_provider.rs`, `queue_age_binding.rs`, `rejection_count.rs`, `retry_count.rs`, `task_duration.rs`, `waiting_duration.rs`, `workflow_metrics.rs`.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
metrics module surface
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible metrics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three report states: zero observed, sample unavailable and positive count; retain distinct scope and status.

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
