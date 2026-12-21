<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_audit_responses.rs`, `legacy_configuration_commands.rs`, `legacy_configuration_responses.rs`, `legacy_error_codes.rs`, `legacy_feature_commands.rs`, `legacy_feature_responses.rs`, `legacy_health_responses.rs`, `legacy_request_commands.rs`, `legacy_service_routes.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 2713.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. Expose only the mapped local interfaces: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_admin_exports.rs`, `legacy_audit_responses.rs`, `legacy_configuration_commands.rs`, `legacy_configuration_responses.rs`, `legacy_error_codes.rs`, `legacy_feature_commands.rs`, `legacy_feature_responses.rs`, `legacy_health_responses.rs`, `legacy_request_commands.rs`, `legacy_rollout_commands.rs`, `legacy_service_routes.rs`. Importing creates no permission, network action or configuration mutation. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_audit_responses.rs`, `legacy_configuration_commands.rs`, `legacy_configuration_responses.rs`, `legacy_error_codes.rs`, `legacy_feature_commands.rs`, `legacy_feature_responses.rs`, `legacy_health_responses.rs`, `legacy_request_commands.rs`, `legacy_service_routes.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Src Compatibility interface composition
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a crash, one durable configuration change is recovered, one pending remains pending; no whole-batch blanket success or duplicate change. For this module, compare closure over `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_audit_responses.rs`, `legacy_configuration_commands.rs`, `legacy_configuration_responses.rs`, `legacy_error_codes.rs`, `legacy_feature_commands.rs`, `legacy_feature_responses.rs`, `legacy_health_responses.rs`, `legacy_request_commands.rs`, `legacy_service_routes.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
