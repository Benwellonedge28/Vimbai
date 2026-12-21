# Ownership

This file owns the migration module surface contract for Admin `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2690.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 2690; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. Expose only the mapped local interfaces: `legacy_actor_provenance.rs`, `legacy_audit_entry.rs`, `legacy_configuration_override.rs`, `legacy_dependency_rules.rs`, `legacy_feature_catalogue.rs`, `legacy_feature_override.rs`, `legacy_feature_request.rs`, `legacy_feature_status.rs`, `legacy_health_catalogue.rs`, `legacy_organisation_configuration.rs`, `legacy_rollout_schedule.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_receipt.rs`, `migration_validation.rs`, `reconciliation.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Migration metadata facade retains original legacy administrative descriptor IDs and exact historical editions separately from proposed mapping and independent owner outcome. Direct child contracts: `legacy_actor_provenance.rs`, `legacy_audit_entry.rs`, `legacy_configuration_override.rs`, `legacy_dependency_rules.rs`, `legacy_feature_catalogue.rs`, `legacy_feature_override.rs`, `legacy_feature_request.rs`, `legacy_feature_status.rs`, `legacy_health_catalogue.rs`, `legacy_organisation_configuration.rs`, `legacy_rollout_schedule.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_receipt.rs`, `migration_validation.rs`, `reconciliation.rs`.

# Integration

```text
approved change manifest and durable per-object outcomes
   ↓
migration module surface
   ↓
safe recovery and verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock legacy F1 label Old and proposed F1 revision2 new label, reconciliation result absent. Preserve old metadata and new proposed mapping, no cutover.

Apply [A06](../../ADMIN-ACCEPTANCE-174.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
