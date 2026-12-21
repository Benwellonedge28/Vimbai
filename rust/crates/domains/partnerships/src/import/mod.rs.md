<!-- Src Import interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `agreement_mapping.rs`, `appropriation_mapping.rs`, `capital_commitment_mapping.rs`, `contribution_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `group_mapping.rs`, `group_member_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `partner_mapping.rs`, `settlement_mapping.rs`, `source_mapping.rs`. The pinned owner design declares `src/import/mod.rs` at line 2409.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. Expose the mapped local interfaces: `agreement_mapping.rs`, `appropriation_mapping.rs`, `capital_commitment_mapping.rs`, `contribution_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `group_mapping.rs`, `group_member_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `partner_mapping.rs`, `settlement_mapping.rs`, `source_mapping.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `agreement_mapping.rs`, `appropriation_mapping.rs`, `capital_commitment_mapping.rs`, `contribution_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `group_mapping.rs`, `group_member_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `partner_mapping.rs`, `settlement_mapping.rs`, `source_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned legacy records and original operation evidence
   ↓
Src Import interface composition
   ↓
storage adapter, recovery and migration review
~~~

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals. For this module, compare closure over `agreement_mapping.rs`, `appropriation_mapping.rs`, `capital_commitment_mapping.rs`, `contribution_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `group_mapping.rs`, `group_member_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `partner_mapping.rs`, `settlement_mapping.rs`, `source_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
