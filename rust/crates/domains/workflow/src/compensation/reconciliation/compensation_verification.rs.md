<!-- Workflow compensation verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensation verification contract for Workflow `compensation/reconciliation`. The planned target `src/compensation/reconciliation/compensation_verification.rs` appears in the pinned master at source line 1369.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Resolve compensation verification using original scoped identity and durable owner evidence. Stopping a task does not erase effects; do not repeat or undo uncertain actions.

# Integration

~~~text
original scoped operation and externally owned decision evidence
   ↓
Workflow compensation verification contract
   ↓
durable recovery and controlled reversals
~~~

# Scalability

No semantic limit is imposed on eligible compensation verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Owner commits once then reply lost; query original receipt before retry. Cancellation records what remains applied, and no automatic reversal or financial write occurs. Verify the compensation verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
