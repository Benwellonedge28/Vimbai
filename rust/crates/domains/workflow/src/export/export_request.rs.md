# Ownership

This file owns the export request contract for Workflow `export`. The planned target `src/export/export_request.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2782.

Exact repository placement verified against [pinned master](../../WORKFLOW-DESIGN.md) line 2782 for `rust/crates/domains/workflow/src/export/export_request.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Carry export request as an explicit export record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: An export request is an inert snapshot selection tied to definition revision and requested manifest, not an import instruction or data disclosure.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
export request
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible export request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic request E1 selects definition D1 edition 2; E2 selects edition 3; neither produces an artifact or changes the definition.

Case trace: [h](../../WORKFLOW-ACCEPTANCE-163.md#h).

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
