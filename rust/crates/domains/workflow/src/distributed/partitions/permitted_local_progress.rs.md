# Ownership

This file owns the permitted local progress contract for Workflow `distributed/partitions`. The planned target `src/distributed/partitions/permitted_local_progress.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 2202.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Carry permitted local progress as an explicit distributed / partitions record within approved scope, keeping planned, acknowledged and independently applied states separate.

Allow only established declared local provisional bookkeeping of workflow state during incomplete coverage; no final or external outcome inferred.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
permitted local progress
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible permitted local progress work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Offline partition stores draft form result and records pending reconciliation. A missing authority/receipt prevents final apply; reconnect requires exact owner proof, not retry by new ID.

Original acceptance context: Apply [G](../../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
