# Ownership

This file owns the participant response contract for Workflow `federation/exchange`. The planned target `src/federation/exchange/participant_response.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2243.

Exact planned location: [pinned master](../../../WORKFLOW-DESIGN.md) line 2243; design only, not implementation or execution evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Qualify participant response against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

Reconciliation rule: A participant response record retains originating request identity and separately observed status.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
participant response
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible participant response work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Responses with same label point to Q1 and Q2; keep distinct references and no inferred effect.

Apply [G](../../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
