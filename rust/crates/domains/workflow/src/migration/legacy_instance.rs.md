# Ownership

This file owns the legacy instance contract for Workflow `migration`. The planned target `src/migration/legacy_instance.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 2864.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Preserve original legacy instance and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

Keep immutable source instance identity, mapped revision and historic events in provenance; do not create a new running workflow from import alone.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
legacy instance
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible legacy instance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Re-import historical I1 and preserve one mapped record. Conflicting same ID/different scope returns conflict; no runtime tasks are started.

Original acceptance context: Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
