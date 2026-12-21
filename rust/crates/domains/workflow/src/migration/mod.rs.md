# Ownership

This file owns the migration module surface contract for Workflow `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 2861.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `legacy_actor_reference.rs`, `legacy_assignment.rs`, `legacy_cancellation.rs`, `legacy_compensation_url.rs`, `legacy_context.rs`, `legacy_current_step_ids.rs`, `legacy_definition.rs`, `legacy_definition_version.rs`, `legacy_history_preservation.rs`, `legacy_instance.rs`, `legacy_orchestration.rs`, `legacy_retry_metadata.rs`, `legacy_service_url.rs`, `legacy_simulated_compensation.rs`, `legacy_simulated_completion.rs`, `legacy_task.rs`, `legacy_timestamp.rs`, `legacy_transition.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing a module is inert and gives no execution authority.

Keep immutable historical records and mapping coverage explicit. Missing mappings preserve unresolved status; legacy URLs are inert text.

# Integration

```text
qualified historical records and inert scenario inputs
   ↓
migration module surface
   ↓
reviewed compatibility/metrics and migration
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import two old administrative actions, one explicit mapping and one missing. Preserve both identities, show one unresolved, and no workflow action or external access is performed.

Original acceptance context: Apply [H](../../WORKFLOW-ACCEPTANCE-163.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
