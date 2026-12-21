# Ownership

This file owns the execution / results module surface contract for Workflow `execution/results`. The planned target `src/execution/results/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1216.

Exact planned location: [pinned master](../../../WORKFLOW-DESIGN.md) line 1216; design only, not implementation or execution evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. Expose mapped local interfaces: `execution_evidence.rs`, `failed_execution.rs`, `pending_execution.rs`, `rejected_execution.rs`, `successful_execution.rs`, `uncertain_execution.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Results facade distinguishes reported failure, unknown and independently verified completion across child contracts. Exact direct child contracts: `execution_evidence.rs`, `failed_execution.rs`, `pending_execution.rs`, `rejected_execution.rs`, `successful_execution.rs`, `uncertain_execution.rs`.

# Integration

```text
approved exact scoped intent and qualified internal owner capability
   ↓
execution / results module surface
   ↓
step evidence and independent outcome reconciliation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible execution / results module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `InstanceId`, `StepId`, `ExpectedRevision`, `CapabilityRef`, `OwnerReceipt`, `OutcomeKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic O1 failure, O2 missing receipt, O3 confirmed receipt; return all statuses and identities intact.

Apply [E](../../../WORKFLOW-ACCEPTANCE-163.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
