# Ownership

This file owns the branch failure contract for Workflow `orchestration/parallel`. The planned target `src/orchestration/parallel/branch_failure.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1276.

Exact repository placement verified against [pinned master](../../../WORKFLOW-DESIGN.md) line 1276 for `rust/crates/domains/workflow/src/orchestration/parallel/branch_failure.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. For branch failure, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition.

Reconciliation rule: Branch failure observations attach to the exact branch instance and source record, independent of sibling outcomes. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
approved exact scoped intent and qualified internal owner capability
   ↓
branch failure
   ↓
step evidence and independent outcome reconciliation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible branch failure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `InstanceId`, `StepId`, `ExpectedRevision`, `CapabilityRef`, `OwnerReceipt`, `OutcomeKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Branch B1 failure record and B2 success record remain separate; aggregate outcome is not inferred from B1 alone.

Case trace: [e](../../../WORKFLOW-ACCEPTANCE-163.md#e).

Apply [E](../../../WORKFLOW-ACCEPTANCE-163.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
