<!-- Distributed / partition reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the partition reconciliation contract for Workflow `distributed/partitions`. The planned target `src/distributed/partitions/partition_reconciliation.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2205.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Carry partition reconciliation as an explicit distributed / partitions record within approved scope, keeping planned, acknowledged and independently applied states separate. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
qualified admission, checkpoint and current worker scope
   ↓
Distributed / partition reconciliation
   ↓
bounded workflow orchestration and recovery
~~~

# Scalability

No semantic limit is imposed on eligible partition reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/distributed/partitions/partition_reconciliation.rs, use an isolated fixture for this contract: Carry partition reconciliation as an explicit distributed / partitions record within approved scope, keeping planned, acknowledged and independently applied states separate. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
