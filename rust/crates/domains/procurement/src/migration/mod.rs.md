<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `duplicate_detection.rs`, `historical_contract_reference.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_order_reference.rs`, `legacy_purchase_reference.rs`, `legacy_receipt_reference.rs`, `legacy_supplier_reference.rs`, `migration_plan.rs`, `opening_commitment_reference.rs`, `paper_import_contract.rs`, `reconciliation.rs`, `spreadsheet_import_contract.rs`, `validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2645.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Expose the mapped child interfaces: `duplicate_detection.rs`, `historical_contract_reference.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_order_reference.rs`, `legacy_purchase_reference.rs`, `legacy_receipt_reference.rs`, `legacy_supplier_reference.rs`, `migration_plan.rs`, `opening_commitment_reference.rs`, `paper_import_contract.rs`, `reconciliation.rs`, `spreadsheet_import_contract.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `duplicate_detection.rs`, `historical_contract_reference.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_order_reference.rs`, `legacy_purchase_reference.rs`, `legacy_receipt_reference.rs`, `legacy_supplier_reference.rs`, `migration_plan.rs`, `opening_commitment_reference.rs`, `paper_import_contract.rs`, `reconciliation.rs`, `spreadsheet_import_contract.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Src Migration module boundary
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. In a synthetic composition fixture, import each previously qualified child (`duplicate_detection.rs`, `historical_contract_reference.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_order_reference.rs`, `legacy_purchase_reference.rs`, `legacy_receipt_reference.rs`, `legacy_supplier_reference.rs`, `migration_plan.rs`, `opening_commitment_reference.rs`, `paper_import_contract.rs`, `reconciliation.rs`, `spreadsheet_import_contract.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
