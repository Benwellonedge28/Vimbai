<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `allocation_export.rs`, `cost_centre_import.rs`, `cost_centre_mapping.rs`, `cost_data_interchange.rs`, `cost_element_mapping.rs`, `cost_object_mapping.rs`, `cost_rate_import.rs`, `cost_register_export.rs`, `cost_sheet_export.rs`, `costing_evidence_export.rs`, `costing_export_request.rs`, `costing_import_request.rs`, `costing_interchange_profile.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_cost_export.rs`, `historical_cost_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `job_cost_import.rs`, `methodology_mapping.rs`, `production_cost_import.rs`, `spreadsheet_cost_import.rs`, `variance_export.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 3262.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Match qualified identities, currency and exact amounts, not totals alone. Handoffs carry evidence status with immutable source provenance. A costing receipt is not an Accounting recognition decision or Ledger Services durable receipt. Declare only these mapped child interfaces: `allocation_export.rs`, `cost_centre_import.rs`, `cost_centre_mapping.rs`, `cost_data_interchange.rs`, `cost_element_mapping.rs`, `cost_object_mapping.rs`, `cost_rate_import.rs`, `cost_register_export.rs`, `cost_sheet_export.rs`, `costing_evidence_export.rs`, `costing_export_request.rs`, `costing_import_request.rs`, `costing_interchange_profile.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_cost_export.rs`, `historical_cost_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `job_cost_import.rs`, `methodology_mapping.rs`, `production_cost_import.rs`, `spreadsheet_cost_import.rs`, `variance_export.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_export.rs`, `cost_centre_import.rs`, `cost_centre_mapping.rs`, `cost_data_interchange.rs`, `cost_element_mapping.rs`, `cost_object_mapping.rs`, `cost_rate_import.rs`, `cost_register_export.rs`, `cost_sheet_export.rs`, `costing_evidence_export.rs`, `costing_export_request.rs`, `costing_import_request.rs`, `costing_interchange_profile.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_cost_export.rs`, `historical_cost_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `job_cost_import.rs`, `methodology_mapping.rs`, `production_cost_import.rs`, `spreadsheet_cost_import.rs`, `variance_export.rs`. Importing the group dispatches no work.

# Integration

~~~text
source domain owners and Ledger Services
   ↓
Src Interoperability module boundary
   ↓
accounting handoff, reviewers and consumers
~~~

# Scalability

No semantic limit is imposed on legitimate interoperability module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ReferenceMismatch`, `ImportAmbiguous`, `ReceiptMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceOwner`, `ScopedReference`, `Revision`, `Amount`, `MapEdition`, `EvidenceStatus`, `LedgerReceiptRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted. In a synthetic composition fixture, import each previously qualified child (`allocation_export.rs`, `cost_centre_import.rs`, `cost_centre_mapping.rs`, `cost_data_interchange.rs`, `cost_element_mapping.rs`, `cost_object_mapping.rs`, `cost_rate_import.rs`, `cost_register_export.rs`, `cost_sheet_export.rs`, `costing_evidence_export.rs`, `costing_export_request.rs`, `costing_import_request.rs`, `costing_interchange_profile.rs`, `export_manifest.rs`, `export_validation.rs`, `historical_cost_export.rs`, `historical_cost_import.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_validation.rs`, `interoperability_validation.rs`, `job_cost_import.rs`, `methodology_mapping.rs`, `production_cost_import.rs`, `spreadsheet_cost_import.rs`, `variance_export.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
