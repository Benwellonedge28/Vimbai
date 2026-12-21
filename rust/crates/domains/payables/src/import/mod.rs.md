<!-- Src Import interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_mapping.rs`, `credit_note_mapping.rs`, `creditor_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `expense_mapping.rs`, `historical_transaction_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `invoice_mapping.rs`, `obligation_mapping.rs`, `opening_balance_mapping.rs`, `payment_mapping.rs`, `source_mapping.rs`. The pinned owner design declares `src/import/mod.rs` at line 2677.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Expose declared child interfaces: `allocation_mapping.rs`, `credit_note_mapping.rs`, `creditor_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `expense_mapping.rs`, `historical_transaction_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `invoice_mapping.rs`, `obligation_mapping.rs`, `opening_balance_mapping.rs`, `payment_mapping.rs`, `source_mapping.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `allocation_mapping.rs`, `credit_note_mapping.rs`, `creditor_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `expense_mapping.rs`, `historical_transaction_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `invoice_mapping.rs`, `obligation_mapping.rs`, `opening_balance_mapping.rs`, `payment_mapping.rs`, `source_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Src Import interface composition
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. For this module, compare closure over `allocation_mapping.rs`, `credit_note_mapping.rs`, `creditor_mapping.rs`, `document_extraction_binding.rs`, `duplicate_detection.rs`, `expense_mapping.rs`, `historical_transaction_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `invoice_mapping.rs`, `obligation_mapping.rs`, `opening_balance_mapping.rs`, `payment_mapping.rs`, `source_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
