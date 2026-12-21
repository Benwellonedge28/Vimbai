<!-- Workflow simulation workload contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the simulation workload contract for Workflow `workloads`. The planned target `src/workloads/simulation_workload.rs` appears in the pinned master at source line 2620.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Keep simulation workload as inert scoped observation or proposal. No independent execution, external communications or security activity follows from this value.

# Integration

~~~text
qualified admission, checkpoint and current worker scope
   ↓
Workflow simulation workload contract
   ↓
bounded workflow orchestration and recovery
~~~

# Scalability

No semantic limit is imposed on eligible simulation workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After worker replacement, stale epoch cannot write. Current worker resolves original operation; an offline owner with revoked grant cannot resume effect. Preserve last verified checkpoint. Verify the simulation workload result tracks its own scoped evidence; an unavailable owner result stays unresolved.
