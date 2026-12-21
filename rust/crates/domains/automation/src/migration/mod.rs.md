# Ownership

This file owns the migration module surface contract for Automation `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2602.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 2602; design only, not implementation or execution evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Suggestions, metrics, simulations and legacy flags remain advisory. Unverified ancient runs are preserved but do not claim actual execution; import of unknown executable content is blocked before any activation. No autonomous offensive or external workflow generation. Expose mapped local interfaces: `cutover.rs`, `historical_preservation.rs`, `identity_mapping.rs`, `legacy_action_migration.rs`, `legacy_execution_migration.rs`, `legacy_metrics_migration.rs`, `legacy_operation_reference.rs`, `legacy_pending_stub.rs`, `legacy_rule_migration.rs`, `legacy_schedule_migration.rs`, `legacy_task_migration.rs`, `legacy_trigger_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_reconciliation.rs`, `rollback.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Migration facade records original and candidate descriptors and unresolved mapping discrepancies. Exact direct child contracts: `cutover.rs`, `historical_preservation.rs`, `identity_mapping.rs`, `legacy_action_migration.rs`, `legacy_execution_migration.rs`, `legacy_metrics_migration.rs`, `legacy_operation_reference.rs`, `legacy_pending_stub.rs`, `legacy_rule_migration.rs`, `legacy_schedule_migration.rs`, `legacy_task_migration.rs`, `legacy_trigger_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_reconciliation.rs`, `rollback.rs`.

# Integration

```text
qualified read-only metrics, history and typed fixture inputs
   ↓
migration module surface
   ↓
inert analyses and cutover decisions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageUnknown`, `UnsafeInput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `SnapshotId`, `LegacyDefinitionRef`, `ModelEdition`, `OutcomeKind`, `Coverage`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two archived references have equal labels but distinct identities; a candidate mapping merges them; report discrepancy.

Apply [Q](../../AUTOMATION-ACCEPTANCE-163.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
