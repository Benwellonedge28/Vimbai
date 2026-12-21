# Ownership

This file owns the compensation dispatch contract for Workflow `compensation/execution`. The planned target `src/compensation/execution/compensation_dispatch.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1362.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1362](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1362).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. For compensation dispatch, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

**File-specific invariant:** Historical compensation handoff observation preserves original operation and distinct requested remedy reference, not actual undo or transfer. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
original scoped operation and externally owned decision evidence
   ↓
compensation dispatch
   ↓
durable recovery and controlled reversals
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible compensation dispatch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../../WORKFLOW-ACCEPTANCE-163.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** O1/C1 handoff observed, independent compensation receipt absent. Keep original effect and unresolved remedy.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.
