# Ownership

This file owns the organisation authority contract for Workflow `federation`. The planned target `src/federation/organisation_authority.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2230.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2230](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2230).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Qualify organisation authority against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

**File-specific invariant:** Organisation agreement evidence descriptor preserves opaque organisation/scope reference and review edition independently of actual cross-scope authorization or disclosure. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
organisation authority
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible organisation authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** O1/v1 prior reviewed reference, requested v2 no current evidence. Leave unqualified and no exchange.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
