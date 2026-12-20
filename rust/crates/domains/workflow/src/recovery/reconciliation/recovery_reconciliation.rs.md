<!-- Recovery / recovery reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery reconciliation contract for Workflow `recovery/reconciliation`. The planned target `src/recovery/reconciliation/recovery_reconciliation.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2288.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Resolve recovery reconciliation using original scoped identity and durable owner evidence. Stopping a task does not erase effects; do not repeat or undo uncertain actions. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
original scoped operation and externally owned decision evidence
   ↓
Recovery / recovery reconciliation
   ↓
durable recovery and controlled reversals
~~~

# Scalability

No semantic limit is imposed on eligible recovery reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/recovery/reconciliation/recovery_reconciliation.rs, use an isolated fixture for this contract: Resolve recovery reconciliation using original scoped identity and durable owner evidence. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
