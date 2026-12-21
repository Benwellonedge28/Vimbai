# Ownership

This file owns the remote action binding contract for Workflow `orchestration/distributed`. The planned target `src/orchestration/distributed/remote_action_binding.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1288.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1288](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1288).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. For remote action binding, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

**File-specific invariant:** Remote-action descriptor is an inert declared capability reference and source edition, independent of any connection or returned owner evidence. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
approved exact scoped intent and qualified internal owner capability
   ↓
remote action binding
   ↓
step evidence and independent outcome reconciliation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible remote action binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `InstanceId`, `StepId`, `ExpectedRevision`, `CapabilityRef`, `OwnerReceipt`, `OutcomeKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../../WORKFLOW-ACCEPTANCE-163.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Record Q1 cites capability C1/v1, result absent; no URL, credential or actual transport operation.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
