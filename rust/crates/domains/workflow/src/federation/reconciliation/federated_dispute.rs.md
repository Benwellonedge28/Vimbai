# Ownership

This file owns the federated dispute contract for Workflow `federation/reconciliation`. The planned target `src/federation/reconciliation/federated_dispute.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2251.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2251](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2251).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Carry federated dispute as an explicit federation / reconciliation record within approved scope, keeping planned, acknowledged and independently applied states separate.

**File-specific invariant:** Dispute metadata preserves original record references and unresolved status without deciding or transmitting a resolution. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
federated dispute
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible federated dispute work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** D1 cites conflicting source labels R1,R2; D2 has no evidence. Retain dispute and unknown outcome.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
