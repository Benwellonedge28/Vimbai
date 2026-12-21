# Ownership

This file owns the interrupted compensation contract for Workflow `recovery/interrupted`. The planned target `src/recovery/interrupted/interrupted_compensation.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 2277.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Resolve interrupted compensation using original scoped identity and durable owner evidence. Stopping a task does not erase effects; do not repeat or undo uncertain actions.

Resolve interruption using original compensation operation and independent owner outcome, without replaying or assuming reversal.

# Integration

```text
original scoped operation and externally owned decision evidence
   ↓
interrupted compensation
   ↓
durable recovery and controlled reversals
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible interrupted compensation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Crash after submitted correction O1 and before response. Mock owner lookup returns pending, so retain uncertain and original history; later qualified receipt applies only once to the status report.

Original acceptance context: Apply [F](../../../WORKFLOW-ACCEPTANCE-163.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
