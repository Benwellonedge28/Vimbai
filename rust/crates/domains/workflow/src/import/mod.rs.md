# Ownership

This file owns the import module surface contract for Workflow `import`. The planned target `src/import/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2781.

Exact planned location: [pinned master](../../WORKFLOW-DESIGN.md) line 2769; design only, not implementation or execution evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `capability_mapping.rs`, `definition_export.rs`, `definition_import.rs`, `disclosure_binding.rs`, `evidence_export.rs`, `export_receipt.rs`, `export_request.rs`, `history_export.rs`, `import_conflict.rs`, `import_preview.rs`, `import_receipt.rs`, `import_request.rs`, `import_validation.rs`, `participant_mapping.rs`, `portable_manifest.rs`, `template_export.rs`, `template_import.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Imported workflow descriptor retains original version and candidate migration status without execution. Exact direct child contracts: `capability_mapping.rs`, `definition_import.rs`, `import_conflict.rs`, `import_preview.rs`, `import_receipt.rs`, `import_request.rs`, `import_validation.rs`, `participant_mapping.rs`, `template_import.rs`.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
import module surface
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import record I1 references v1, candidate conversion v2 unreviewed; retain v1 and pending status.

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
