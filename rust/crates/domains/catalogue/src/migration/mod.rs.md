<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `historical_reference_preservation.rs`, `legacy_identifier_mapping.rs`, `legacy_item_mapping.rs`, `legacy_price_mapping.rs`, `legacy_service_mapping.rs`, `migration_checkpoint.rs`, `migration_descriptor.rs`, `migration_receipt.rs`, `migration_verification.rs`, `source_authority_resolution.rs`, `staged_migration.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2421.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Expose these mapped children: `historical_reference_preservation.rs`, `legacy_identifier_mapping.rs`, `legacy_item_mapping.rs`, `legacy_price_mapping.rs`, `legacy_service_mapping.rs`, `migration_checkpoint.rs`, `migration_descriptor.rs`, `migration_receipt.rs`, `migration_verification.rs`, `source_authority_resolution.rs`, `staged_migration.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `historical_reference_preservation.rs`, `legacy_identifier_mapping.rs`, `legacy_item_mapping.rs`, `legacy_price_mapping.rs`, `legacy_service_mapping.rs`, `migration_checkpoint.rs`, `migration_descriptor.rs`, `migration_receipt.rs`, `migration_verification.rs`, `source_authority_resolution.rs`, `staged_migration.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Src Migration module boundary
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. In a synthetic composition fixture, import each previously qualified child (`historical_reference_preservation.rs`, `legacy_identifier_mapping.rs`, `legacy_item_mapping.rs`, `legacy_price_mapping.rs`, `legacy_service_mapping.rs`, `migration_checkpoint.rs`, `migration_descriptor.rs`, `migration_receipt.rs`, `migration_verification.rs`, `source_authority_resolution.rs`, `staged_migration.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
