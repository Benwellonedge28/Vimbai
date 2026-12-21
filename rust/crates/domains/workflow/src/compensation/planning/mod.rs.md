# Ownership

This file owns the compensation / planning module surface contract for Workflow `compensation/planning`. The planned target `src/compensation/planning/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1352.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1352](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1352).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Expose mapped local interfaces: `compensatable_effect.rs`, `compensation_dependency.rs`, `compensation_order.rs`, `compensation_plan.rs`, `irreversible_effect.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: compensatable_effect.rs, compensation_dependency.rs, compensation_order.rs, compensation_plan.rs, irreversible_effect.rs. Compensation planning records retain original effect reference, candidate remedy and declared irreversible classification independent of actual financial change. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `compensatable_effect.rs.md`, `compensation_dependency.rs.md`, `compensation_order.rs.md`, `compensation_plan.rs.md`, `irreversible_effect.rs.md`.

# Integration

```text
original scoped operation and externally owned decision evidence
   ↓
compensation / planning module surface
   ↓
durable recovery and controlled reversals
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible compensation / planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** One effect has candidate remedy, another explicit irreversible label. No compensation performed by facade.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.
