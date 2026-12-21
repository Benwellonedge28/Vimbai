<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `assessment_export.rs`, `compliance_export_request.rs`, `compliance_interchange_profile.rs`, `control_framework_mapping.rs`, `control_import.rs`, `control_register_export.rs`, `evidence_import.rs`, `evidence_interchange.rs`, `evidence_package_export.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_compliance_export.rs`, `historical_compliance_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `jurisdiction_mapping.rs`, `obligation_import.rs`, `obligation_register_export.rs`, `privacy_register_export.rs`, `privacy_register_import.rs`, `regulation_import.rs`, `regulatory_import_request.rs`, `regulatory_report_export.rs`, `regulatory_report_mapping.rs`, `requirement_mapping.rs`, `xbrl_reference.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 2972.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Atomic owned effects and outcomes when supported; unknown uses original operation lookup. Offline grant cannot survive revocation. Verify snapshot record lineage and exact scope before cutover; equal counts and checksum validity alone cannot qualify history. Expose mapped local interfaces: `assessment_export.rs`, `compliance_export_request.rs`, `compliance_interchange_profile.rs`, `control_framework_mapping.rs`, `control_import.rs`, `control_register_export.rs`, `evidence_import.rs`, `evidence_interchange.rs`, `evidence_package_export.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_compliance_export.rs`, `historical_compliance_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `jurisdiction_mapping.rs`, `obligation_import.rs`, `obligation_register_export.rs`, `privacy_register_export.rs`, `privacy_register_import.rs`, `regulation_import.rs`, `regulatory_import_request.rs`, `regulatory_report_export.rs`, `regulatory_report_mapping.rs`, `requirement_mapping.rs`, `xbrl_reference.rs`. Importing them does not activate policy or perform an external action. Expose each previously verified child interface only in its declared role: `assessment_export.rs`, `compliance_export_request.rs`, `compliance_interchange_profile.rs`, `control_framework_mapping.rs`, `control_import.rs`, `control_register_export.rs`, `evidence_import.rs`, `evidence_interchange.rs`, `evidence_package_export.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_compliance_export.rs`, `historical_compliance_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `jurisdiction_mapping.rs`, `obligation_import.rs`, `obligation_register_export.rs`, `privacy_register_export.rs`, `privacy_register_import.rs`, `regulation_import.rs`, `regulatory_import_request.rs`, `regulatory_report_export.rs`, `regulatory_report_mapping.rs`, `requirement_mapping.rs`, `xbrl_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operation and qualified durable receipts
   ↓
Src Interoperability module boundary
   ↓
recoverable assessments and migration
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `RecordRevision`, `SourceRef`, `EvidenceReceipt`, `SnapshotId`, `MappingEdition`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An authorized case update commits, reply lost; recover same result once. Changed source lineage with equal counts blocks migration and no closed case is silently rewritten. In a synthetic composition fixture, import each previously qualified child (`assessment_export.rs`, `compliance_export_request.rs`, `compliance_interchange_profile.rs`, `control_framework_mapping.rs`, `control_import.rs`, `control_register_export.rs`, `evidence_import.rs`, `evidence_interchange.rs`, `evidence_package_export.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_compliance_export.rs`, `historical_compliance_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `jurisdiction_mapping.rs`, `obligation_import.rs`, `obligation_register_export.rs`, `privacy_register_export.rs`, `privacy_register_import.rs`, `regulation_import.rs`, `regulatory_import_request.rs`, `regulatory_report_export.rs`, `regulatory_report_mapping.rs`, `requirement_mapping.rs`, `xbrl_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
