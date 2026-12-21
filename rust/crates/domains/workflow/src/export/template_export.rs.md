# Ownership

This file owns the template export contract for Workflow `export`. The planned target `src/export/template_export.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2784.

Exact repository placement verified against [pinned master](../../WORKFLOW-DESIGN.md) line 2784 for `rust/crates/domains/workflow/src/export/template_export.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Carry template export as an explicit export record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: A template export descriptor preserves template identity, edition and portable representation separately from import validation.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
template export
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible template export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Template T4 edition 2 and edition 3 produce distinct inert manifest descriptions, with no archive, transfer or import side effect.

Case trace: [h](../../WORKFLOW-ACCEPTANCE-163.md#h).

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
