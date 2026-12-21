<!-- Workflow consistency verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the consistency verification contract for Workflow `distributed/consistency`. The planned target `src/distributed/consistency/consistency_verification.rs` appears in the pinned master at source line 2213.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Record exact meaning and original owner of consistency verification; plans, delivery acknowledgments and durable owner results are not interchangeable.

# Integration

~~~text
qualified admission, checkpoint and current worker scope
   ↓
Workflow consistency verification contract
   ↓
bounded workflow orchestration and recovery
~~~

# Scalability

No semantic limit is imposed on eligible consistency verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After worker replacement, stale epoch cannot write. Current worker resolves original operation; an offline owner with revoked grant cannot resume effect. Preserve last verified checkpoint. Verify the consistency verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
