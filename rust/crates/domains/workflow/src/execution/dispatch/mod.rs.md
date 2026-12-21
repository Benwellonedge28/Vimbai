# Ownership

This file owns the execution / dispatch module surface contract for Workflow `execution/dispatch`. The planned target `src/execution/dispatch/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1200.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1200](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1200).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. Expose mapped local interfaces: `capability_dispatch.rs`, `dispatch_authorisation.rs`, `dispatch_receipt.rs`, `dispatch_request.rs`, `runtime_binding.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly capability_dispatch.rs, dispatch_authorisation.rs, dispatch_receipt.rs, dispatch_request.rs, runtime_binding.rs. Requested/observed dispatch metadata and opaque authority evidence are separate; missing proof stays unresolved. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `capability_dispatch.rs.md`, `dispatch_authorisation.rs.md`, `dispatch_receipt.rs.md`, `dispatch_request.rs.md`, `runtime_binding.rs.md`.

# Integration

```text
approved exact scoped intent and qualified internal owner capability
   ↓
execution / dispatch module surface
   ↓
step evidence and independent outcome reconciliation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible execution / dispatch module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** O1/v2 request review v1, no qualified dispatch or owner effect.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
