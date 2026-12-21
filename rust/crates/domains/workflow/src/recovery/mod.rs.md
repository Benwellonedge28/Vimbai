# Ownership

This file owns the recovery module surface contract for Workflow `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2267.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2267](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2267).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Expose mapped local interfaces: `interrupted/`, `reconciliation/`, `recovery_context.rs`, `recovery_plan.rs`, `verification/`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly interrupted/mod.rs, reconciliation/mod.rs, recovery_context.rs, recovery_plan.rs, verification/mod.rs. Recovery catalogue preserves original operation and historical interruption/result observations, not actual repair or retry. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `interrupted/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery_context.rs.md`, `recovery_plan.rs.md`, `verification/mod.rs.md`.

# Integration

```text
original scoped operation and externally owned decision evidence
   ↓
recovery module surface
   ↓
durable recovery and controlled reversals
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../WORKFLOW-ACCEPTANCE-163.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** O1 handoff label and outcome unknown, no new attempt.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.
