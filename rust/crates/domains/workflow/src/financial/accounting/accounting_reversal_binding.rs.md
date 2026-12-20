<!-- Workflow accounting reversal binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the accounting reversal binding contract for Workflow `financial/accounting`. The planned target `src/financial/accounting/accounting_reversal_binding.rs` appears in the pinned master at source line 1941.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. Carry accounting reversal binding as an explicit financial / accounting record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Integration

~~~text
approved exact scoped intent and qualified internal owner capability
   ↓
Workflow accounting reversal binding contract
   ↓
step evidence and independent outcome reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible accounting reversal binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `InstanceId`, `StepId`, `ExpectedRevision`, `CapabilityRef`, `OwnerReceipt`, `OutcomeKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A legacy workflow marks two steps completed without requests. Compatibility output remains reproducible but new qualified outcome is simulated/not dispatched. A protected posting candidate waits for the Ledger Services receipt. Verify the accounting reversal binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
