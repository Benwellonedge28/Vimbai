# Ownership

This file owns the legacy orchestration contract for Workflow `migration`. The planned target `src/migration/legacy_orchestration.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 2869.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Preserve original legacy orchestration and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

Retain linked legacy orchestration description and known states as historical metadata, distinct from an active plan or worker permission.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
legacy orchestration
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible legacy orchestration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import old orchestration with two planned phases and no owner proof. Report preserved plan only; a duplicate import adds no executable action or started instance.

Original acceptance context: Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
