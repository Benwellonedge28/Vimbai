<!-- Src Extraction interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `extracted_credit_note_binding.rs`, `extracted_invoice_binding.rs`, `extracted_receipt_binding.rs`, `extracted_statement_binding.rs`, `extraction_confidence_binding.rs`, `extraction_provenance.rs`, `extraction_request_binding.rs`, `extraction_validation.rs`, `field_mapping.rs`, `human_review_binding.rs`. The pinned owner design declares `src/extraction/mod.rs` at line 2048.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Expose declared child interfaces: `extracted_credit_note_binding.rs`, `extracted_invoice_binding.rs`, `extracted_receipt_binding.rs`, `extracted_statement_binding.rs`, `extraction_confidence_binding.rs`, `extraction_provenance.rs`, `extraction_request_binding.rs`, `extraction_validation.rs`, `field_mapping.rs`, `human_review_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `extracted_credit_note_binding.rs`, `extracted_invoice_binding.rs`, `extracted_receipt_binding.rs`, `extracted_statement_binding.rs`, `extraction_confidence_binding.rs`, `extraction_provenance.rs`, `extraction_request_binding.rs`, `extraction_validation.rs`, `field_mapping.rs`, `human_review_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Src Extraction interface composition
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible extraction module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. For this module, compare closure over `extracted_credit_note_binding.rs`, `extracted_invoice_binding.rs`, `extracted_receipt_binding.rs`, `extracted_statement_binding.rs`, `extraction_confidence_binding.rs`, `extraction_provenance.rs`, `extraction_request_binding.rs`, `extraction_validation.rs`, `field_mapping.rs`, `human_review_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
