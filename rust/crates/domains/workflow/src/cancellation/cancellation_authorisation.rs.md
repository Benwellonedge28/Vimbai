# Ownership

This file owns the cancellation authorisation contract for Workflow `cancellation`. The planned target `src/cancellation/cancellation_authorisation.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 1636.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Qualify cancellation authorisation against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

Represent a scoped decision reference supplied by the responsible owner, independently from the request or effect; this record cannot confer authority by itself.

# Integration

```text
original scoped operation and externally owned decision evidence
   ↓
cancellation authorisation
   ↓
durable recovery and controlled reversals
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible cancellation authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Owner approves scoped request C1 for T1/r2. A decision for T2 or expired r1 remains unrelated and no cancellation is initiated in the fixture.

Original acceptance context: Apply [F](../../WORKFLOW-ACCEPTANCE-163.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
