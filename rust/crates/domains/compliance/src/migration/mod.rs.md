<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `incomplete_register_detection.rs`, `invalid_status_detection.rs`, `legacy_consent_migration.rs`, `legacy_control_migration.rs`, `legacy_control_test_migration.rs`, `legacy_deficiency_migration.rs`, `legacy_privacy_api.rs`, `legacy_privacy_request_migration.rs`, `legacy_record_mapping.rs`, `legacy_regulation_api.rs`, `legacy_regulation_migration.rs`, `legacy_risk_api.rs`, `legacy_risk_migration.rs`, `legacy_sox_api.rs`, `legacy_status_mapping.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `rollback.rs`, `schema_compatibility.rs`, `unsupported_pass_detection.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3010.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Atomic owned effects and outcomes when supported; unknown uses original operation lookup. Offline grant cannot survive revocation. Verify snapshot record lineage and exact scope before cutover; equal counts and checksum validity alone cannot qualify history. Expose mapped local interfaces: `cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `incomplete_register_detection.rs`, `invalid_status_detection.rs`, `legacy_consent_migration.rs`, `legacy_control_migration.rs`, `legacy_control_test_migration.rs`, `legacy_deficiency_migration.rs`, `legacy_privacy_api.rs`, `legacy_privacy_request_migration.rs`, `legacy_record_mapping.rs`, `legacy_regulation_api.rs`, `legacy_regulation_migration.rs`, `legacy_risk_api.rs`, `legacy_risk_migration.rs`, `legacy_sox_api.rs`, `legacy_status_mapping.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `rollback.rs`, `schema_compatibility.rs`, `unsupported_pass_detection.rs`. Importing them does not activate policy or perform an external action. Expose each previously verified child interface only in its declared role: `cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `incomplete_register_detection.rs`, `invalid_status_detection.rs`, `legacy_consent_migration.rs`, `legacy_control_migration.rs`, `legacy_control_test_migration.rs`, `legacy_deficiency_migration.rs`, `legacy_privacy_api.rs`, `legacy_privacy_request_migration.rs`, `legacy_record_mapping.rs`, `legacy_regulation_api.rs`, `legacy_regulation_migration.rs`, `legacy_risk_api.rs`, `legacy_risk_migration.rs`, `legacy_sox_api.rs`, `legacy_status_mapping.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `rollback.rs`, `schema_compatibility.rs`, `unsupported_pass_detection.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operation and qualified durable receipts
   ↓
Src Migration module boundary
   ↓
recoverable assessments and migration
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `RecordRevision`, `SourceRef`, `EvidenceReceipt`, `SnapshotId`, `MappingEdition`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An authorized case update commits, reply lost; recover same result once. Changed source lineage with equal counts blocks migration and no closed case is silently rewritten. In a synthetic composition fixture, import each previously qualified child (`cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `incomplete_register_detection.rs`, `invalid_status_detection.rs`, `legacy_consent_migration.rs`, `legacy_control_migration.rs`, `legacy_control_test_migration.rs`, `legacy_deficiency_migration.rs`, `legacy_privacy_api.rs`, `legacy_privacy_request_migration.rs`, `legacy_record_mapping.rs`, `legacy_regulation_api.rs`, `legacy_regulation_migration.rs`, `legacy_risk_api.rs`, `legacy_risk_migration.rs`, `legacy_sox_api.rs`, `legacy_status_mapping.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `rollback.rs`, `schema_compatibility.rs`, `unsupported_pass_detection.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
