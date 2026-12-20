<!-- Src Federation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `classification_mapping.rs`, `disclosure_binding.rs`, `exchange_agreement_reference.rs`, `external_catalogue_reference.rs`, `external_offering_reference.rs`, `external_revision_reference.rs`, `federated_price_reference.rs`, `federation_verification.rs`, `reconciliation.rs`, `source_authority_binding.rs`. The pinned owner design declares `src/federation/mod.rs` at line 1924.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Expose these mapped children: `classification_mapping.rs`, `disclosure_binding.rs`, `exchange_agreement_reference.rs`, `external_catalogue_reference.rs`, `external_offering_reference.rs`, `external_revision_reference.rs`, `federated_price_reference.rs`, `federation_verification.rs`, `reconciliation.rs`, `source_authority_binding.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `classification_mapping.rs`, `disclosure_binding.rs`, `exchange_agreement_reference.rs`, `external_catalogue_reference.rs`, `external_offering_reference.rs`, `external_revision_reference.rs`, `federated_price_reference.rs`, `federation_verification.rs`, `reconciliation.rs`, `source_authority_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Src Federation interface composition
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible federation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. For this module, compare closure over `classification_mapping.rs`, `disclosure_binding.rs`, `exchange_agreement_reference.rs`, `external_catalogue_reference.rs`, `external_offering_reference.rs`, `external_revision_reference.rs`, `federated_price_reference.rs`, `federation_verification.rs`, `reconciliation.rs`, `source_authority_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
