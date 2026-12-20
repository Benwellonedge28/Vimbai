<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `compatibility_verification.rs`, `contract_version_mapping.rs`, `deprecation_binding.rs`, `exact_money_conversion.rs`, `historical_cost_mapping.rs`, `legacy_inventory_contract.rs`, `legacy_method_mapping.rs`, `legacy_request_adapter.rs`, `legacy_response_adapter.rs`, `legacy_service_binding.rs`, `legacy_valuation_input.rs`, `legacy_valuation_output.rs`, `migration_receipt.rs`, `migration_reconciliation.rs`, `migration_validation.rs`, `opening_position_migration.rs`, `quantity_conversion.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3281.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. Expose these mapped children: `compatibility_verification.rs`, `contract_version_mapping.rs`, `deprecation_binding.rs`, `exact_money_conversion.rs`, `historical_cost_mapping.rs`, `legacy_inventory_contract.rs`, `legacy_method_mapping.rs`, `legacy_request_adapter.rs`, `legacy_response_adapter.rs`, `legacy_service_binding.rs`, `legacy_valuation_input.rs`, `legacy_valuation_output.rs`, `migration_receipt.rs`, `migration_reconciliation.rs`, `migration_validation.rs`, `opening_position_migration.rs`, `quantity_conversion.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `compatibility_verification.rs`, `contract_version_mapping.rs`, `deprecation_binding.rs`, `exact_money_conversion.rs`, `historical_cost_mapping.rs`, `legacy_inventory_contract.rs`, `legacy_method_mapping.rs`, `legacy_request_adapter.rs`, `legacy_response_adapter.rs`, `legacy_service_binding.rs`, `legacy_valuation_input.rs`, `legacy_valuation_output.rs`, `migration_receipt.rs`, `migration_reconciliation.rs`, `migration_validation.rs`, `opening_position_migration.rs`, `quantity_conversion.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized stock snapshots and original evidence
   ↓
Src Migration module boundary
   ↓
qualified read, simulation or controlled migration
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageIncomplete`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Cursor`, `PolicyRevision`, `SourceRef`, `MappingEdition`, `EvidenceCoverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two warehouses with equal totals swap their lot IDs during test migration. Block cutover; no production change or cross-scope disclosure, and original confirmed stock remains available. In a synthetic composition fixture, import each previously qualified child (`compatibility_verification.rs`, `contract_version_mapping.rs`, `deprecation_binding.rs`, `exact_money_conversion.rs`, `historical_cost_mapping.rs`, `legacy_inventory_contract.rs`, `legacy_method_mapping.rs`, `legacy_request_adapter.rs`, `legacy_response_adapter.rs`, `legacy_service_binding.rs`, `legacy_valuation_input.rs`, `legacy_valuation_output.rs`, `migration_receipt.rs`, `migration_reconciliation.rs`, `migration_validation.rs`, `opening_position_migration.rs`, `quantity_conversion.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
