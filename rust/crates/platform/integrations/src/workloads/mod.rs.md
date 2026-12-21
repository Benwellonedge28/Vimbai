# Ownership

This file owns the workloads module surface contract for Integrations `workloads`. The planned target `src/workloads/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2542.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2542; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Expose the mapped local interfaces: `export_workload.rs`, `import_workload.rs`, `migration_workload.rs`, `polling_workload.rs`, `reconciliation_workload.rs`, `recovery_workload.rs`, `resource_requirements.rs`, `streaming_workload.rs`, `workload_descriptor.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Workload catalogue facade retains each workload kind and source descriptor separately, rather than treating planned workloads as completed. Direct child contracts: `export_workload.rs`, `import_workload.rs`, `migration_workload.rs`, `polling_workload.rs`, `reconciliation_workload.rs`, `recovery_workload.rs`, `resource_requirements.rs`, `streaming_workload.rs`, `workload_descriptor.rs`.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
workloads module surface
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic export workload planned and reconciliation workload observed have distinct labels; summary lists both and reports no completed export.

Apply [I06](../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
