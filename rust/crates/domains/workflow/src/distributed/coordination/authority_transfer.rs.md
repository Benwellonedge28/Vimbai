# Ownership

This file owns the authority transfer contract for Workflow `distributed/coordination`. The planned target `src/distributed/coordination/authority_transfer.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 2197.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Qualify authority transfer against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

Model qualified administrative authority-transfer evidence and exact takeover boundary, without implementing grant exchange or external execution.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
authority transfer
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible authority transfer work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Owner approved handoff for case I1 from A to B at revision r3. B/r2 cannot qualify and missing acceptance leaves A's latest qualified status separately visible.

Original acceptance context: Apply [G](../../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
