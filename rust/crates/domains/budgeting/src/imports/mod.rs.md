<!-- Src Imports interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `appropriation_export.rs`, `budget_export.rs`, `budget_export_request.rs`, `budget_import_request.rs`, `commitment_export.rs`, `csv_budget_reference.rs`, `evidence_export.rs`, `export_manifest.rs`, `export_validation.rs`, `external_budget_reference.rs`, `forecast_export.rs`, `historical_budget_export.rs`, `historical_budget_import.rs`, `import_mapping.rs`, `import_profile.rs`, `import_receipt.rs`, `import_validation.rs`, `scanned_budget_reference.rs`, `scenario_export.rs`, `spreadsheet_budget_reference.rs`. The pinned owner design declares `src/imports/mod.rs` at line 2864.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Expose declared child interfaces: `appropriation_export.rs`, `budget_export.rs`, `budget_export_request.rs`, `budget_import_request.rs`, `commitment_export.rs`, `csv_budget_reference.rs`, `evidence_export.rs`, `export_manifest.rs`, `export_validation.rs`, `external_budget_reference.rs`, `forecast_export.rs`, `historical_budget_export.rs`, `historical_budget_import.rs`, `import_mapping.rs`, `import_profile.rs`, `import_receipt.rs`, `import_validation.rs`, `scanned_budget_reference.rs`, `scenario_export.rs`, `spreadsheet_budget_reference.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `appropriation_export.rs`, `budget_export.rs`, `budget_export_request.rs`, `budget_import_request.rs`, `commitment_export.rs`, `csv_budget_reference.rs`, `evidence_export.rs`, `export_manifest.rs`, `export_validation.rs`, `external_budget_reference.rs`, `forecast_export.rs`, `historical_budget_export.rs`, `historical_budget_import.rs`, `import_mapping.rs`, `import_profile.rs`, `import_receipt.rs`, `import_validation.rs`, `scanned_budget_reference.rs`, `scenario_export.rs`, `spreadsheet_budget_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
legacy and qualified original records
   ↓
Src Imports interface composition
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible imports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. For this module, compare closure over `appropriation_export.rs`, `budget_export.rs`, `budget_export_request.rs`, `budget_import_request.rs`, `commitment_export.rs`, `csv_budget_reference.rs`, `evidence_export.rs`, `export_manifest.rs`, `export_validation.rs`, `external_budget_reference.rs`, `forecast_export.rs`, `historical_budget_export.rs`, `historical_budget_import.rs`, `import_mapping.rs`, `import_profile.rs`, `import_receipt.rs`, `import_validation.rs`, `scanned_budget_reference.rs`, `scenario_export.rs`, `spreadsheet_budget_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
