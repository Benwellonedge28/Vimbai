<!-- Src Import Processing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `catalogue_mapping.rs`, `conflict_detection.rs`, `duplicate_detection_binding.rs`, `identity_resolution.rs`, `import_checkpoint.rs`, `import_commitment.rs`, `staged_validation.rs`. The pinned owner design declares `src/import/processing/mod.rs` at line 1663.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Expose these mapped children: `catalogue_mapping.rs`, `conflict_detection.rs`, `duplicate_detection_binding.rs`, `identity_resolution.rs`, `import_checkpoint.rs`, `import_commitment.rs`, `staged_validation.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `catalogue_mapping.rs`, `conflict_detection.rs`, `duplicate_detection_binding.rs`, `identity_resolution.rs`, `import_checkpoint.rs`, `import_commitment.rs`, `staged_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Src Import Processing interface composition
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible import / processing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. For this module, compare closure over `catalogue_mapping.rs`, `conflict_detection.rs`, `duplicate_detection_binding.rs`, `identity_resolution.rs`, `import_checkpoint.rs`, `import_commitment.rs`, `staged_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
