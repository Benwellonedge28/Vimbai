# Ownership

This file owns the legacy orchestration commands contract for Workflow `compatibility`. The planned target `src/compatibility/legacy_orchestration_commands.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 2904.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Preserve original legacy orchestration commands and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

Translate only supported legacy orchestration command variants with explicit scoped mappings, preserving unsupported variants as typed failures.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
legacy orchestration commands
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible legacy orchestration commands work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Map old business workflow status query to known scoped instance. Unknown mutation command must not fall back to starting or advancing another orchestration.

Original acceptance context: Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
