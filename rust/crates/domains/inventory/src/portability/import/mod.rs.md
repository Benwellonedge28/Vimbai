<!-- Src Portability Import interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_import.rs`, `cost_layer_import.rs`, `document_extraction_binding.rs`, `duplicate_detection_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `location_import.rs`, `movement_import.rs`, `opening_stock_import.rs`, `product_reference_mapping.rs`, `serial_import.rs`, `staged_validation.rs`, `warehouse_import.rs`. The pinned owner design declares `src/portability/import/mod.rs` at line 3224.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. Expose these mapped children: `batch_import.rs`, `cost_layer_import.rs`, `document_extraction_binding.rs`, `duplicate_detection_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `location_import.rs`, `movement_import.rs`, `opening_stock_import.rs`, `product_reference_mapping.rs`, `serial_import.rs`, `staged_validation.rs`, `warehouse_import.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `batch_import.rs`, `cost_layer_import.rs`, `document_extraction_binding.rs`, `duplicate_detection_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `location_import.rs`, `movement_import.rs`, `opening_stock_import.rs`, `product_reference_mapping.rs`, `serial_import.rs`, `staged_validation.rs`, `warehouse_import.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized stock snapshots and original evidence
   ↓
Src Portability Import interface composition
   ↓
qualified read, simulation or controlled migration
~~~

# Scalability

No semantic limit is imposed on eligible portability / import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageIncomplete`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Cursor`, `PolicyRevision`, `SourceRef`, `MappingEdition`, `EvidenceCoverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two warehouses with equal totals swap their lot IDs during test migration. Block cutover; no production change or cross-scope disclosure, and original confirmed stock remains available. For this module, compare closure over `batch_import.rs`, `cost_layer_import.rs`, `document_extraction_binding.rs`, `duplicate_detection_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `location_import.rs`, `movement_import.rs`, `opening_stock_import.rs`, `product_reference_mapping.rs`, `serial_import.rs`, `staged_validation.rs`, `warehouse_import.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
