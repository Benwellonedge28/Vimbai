# Ownership

This file owns the adaptation module surface contract for Workflow `adaptation`. The planned target `src/adaptation/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 1710.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Expose mapped local interfaces: `adaptation_authorisation.rs`, `adaptation_context.rs`, `adaptation_history.rs`, `adaptation_policy.rs`, `adaptation_receipt.rs`, `adaptation_request.rs`, `adaptation_validation.rs`, `conditional_task_insertion.rs`, `optional_task_activation.rs`, `participant_substitution.rs`, `process_constraint.rs`, `route_adaptation.rs`. Importing a module is inert and gives no execution authority.

The adaptation facade separates suggested graph revisions from their reviewed and published editions.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
adaptation module surface
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible adaptation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A suggested revision P3 references current published P2; the preview shows proposed P3 and keeps P2 as current.

Apply [G](../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
