# Ownership

This file owns the workloads module surface contract for Taxation `workloads`. The planned target `src/workloads/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2869.


Exact planned placement: [pinned master](../../TAXATION-DESIGN.md) at source line 2869; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `assessment_workload.rs`, `batch_tax_workload.rs`, `cancellation_contract.rs`, `checkpoint_binding.rs`, `legislation_update_workload.rs`, `partitioning_contract.rs`, `payroll_tax_workload.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `return_preparation_workload.rs`, `streaming_contract.rs`, `tax_planning_workload.rs`, `transaction_tax_workload.rs`, `workload_descriptor.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Workload descriptors distinguish requested capacity, checkpoint evidence and completed result records; an accepted queue entry is not a completed tax report.

# Integration

```text
current scoped approved policy and original evidence
   ↓
workloads module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Synthetic workload W has descriptor D and checkpoint C but no completed result; both appear without asserting report creation or filing.

Apply [H](../../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
