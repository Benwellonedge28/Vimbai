# Ownership

This file owns the workloads module surface contract for Workflow `workloads`. The planned target `src/workloads/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 2611.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Expose mapped local interfaces: `batch_initiation_workload.rs`, `cancellation_contract.rs`, `checkpoint_contract.rs`, `compensation_workload.rs`, `instance_execution_workload.rs`, `migration_workload.rs`, `parallel_execution_workload.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `runtime_binding.rs`, `simulation_workload.rs`, `streaming_contract.rs`, `task_processing_workload.rs`, `workload_descriptor.rs`. Importing a module is inert and gives no execution authority.

Provide configured resource, checkpoint, partial coverage and cancellation boundaries without hiding unfinished administrative work.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
workloads module surface
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A requested complete records scan stops after two pages at a configured budget. Owner result contains those pages, an explicit continuation and incomplete status; no claims of full coverage.

Original acceptance context: Apply [G](../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
