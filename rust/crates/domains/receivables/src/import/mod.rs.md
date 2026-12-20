<!-- Src Import interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_mapping.rs`, `debtor_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_validation.rs`, `opening_balance_mapping.rs`, `receipt_mapping.rs`, `recovery_mapping.rs`. The pinned owner design declares `src/import/mod.rs` at line 2887.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Expose declared child interfaces: `ageing_mapping.rs`, `allocation_mapping.rs`, `debtor_mapping.rs`, `duplicate_detection.rs`, `impairment_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `invoice_mapping.rs`, `opening_balance_mapping.rs`, `receipt_mapping.rs`, `receivable_mapping.rs`, `recovery_mapping.rs`, `source_mapping.rs`, `write_off_mapping.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `allocation_mapping.rs`, `debtor_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_validation.rs`, `opening_balance_mapping.rs`, `receipt_mapping.rs`, `recovery_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Src Import interface composition
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. For this module, compare closure over `allocation_mapping.rs`, `debtor_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_validation.rs`, `opening_balance_mapping.rs`, `receipt_mapping.rs`, `recovery_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
