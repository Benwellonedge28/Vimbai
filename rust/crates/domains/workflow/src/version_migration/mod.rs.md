# Ownership

This file owns the version migration module surface contract for Workflow `version_migration`. The planned target `src/version_migration/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2804.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `active_task_mapping.rs`, `active_token_mapping.rs`, `completed_effect_preservation.rs`, `migration_authorisation.rs`, `migration_compatibility.rs`, `migration_execution.rs`, `migration_receipt.rs`, `migration_request.rs`, `migration_verification.rs`, `node_mapping.rs`, `source_definition_version.rs`, `target_definition_version.rs`, `transition_mapping.rs`, `variable_mapping.rs`. Importing a module is inert and gives no execution authority.

Migration records preserve source model identity and report unmatched references before qualifying a proposed mapping.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
version migration module surface
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible version migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A source workflow D2 includes review task R absent in the destination edition; mark unresolved mapping and preserve D2's original task history.

Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
