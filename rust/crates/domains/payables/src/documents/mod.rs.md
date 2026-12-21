<!-- Src Documents interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `credit_note_binding.rs`, `debit_note_binding.rs`, `delivery_note_binding.rs`, `dispute_document_binding.rs`, `document_verification_binding.rs`, `expense_receipt_binding.rs`, `goods_receipt_binding.rs`, `payment_voucher_binding.rs`, `purchase_order_binding.rs`, `reimbursement_voucher_binding.rs`, `remittance_advice_binding.rs`, `retention_certificate_binding.rs`, `settlement_confirmation_binding.rs`, `supplier_invoice_binding.rs`, `supplier_statement_binding.rs`. The pinned owner design declares `src/documents/mod.rs` at line 2026.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Expose declared child interfaces: `credit_note_binding.rs`, `debit_note_binding.rs`, `delivery_note_binding.rs`, `dispute_document_binding.rs`, `document_verification_binding.rs`, `expense_receipt_binding.rs`, `goods_receipt_binding.rs`, `payment_voucher_binding.rs`, `purchase_order_binding.rs`, `reimbursement_voucher_binding.rs`, `remittance_advice_binding.rs`, `retention_certificate_binding.rs`, `settlement_confirmation_binding.rs`, `supplier_invoice_binding.rs`, `supplier_statement_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `credit_note_binding.rs`, `debit_note_binding.rs`, `delivery_note_binding.rs`, `dispute_document_binding.rs`, `document_verification_binding.rs`, `expense_receipt_binding.rs`, `goods_receipt_binding.rs`, `payment_voucher_binding.rs`, `purchase_order_binding.rs`, `reimbursement_voucher_binding.rs`, `remittance_advice_binding.rs`, `retention_certificate_binding.rs`, `settlement_confirmation_binding.rs`, `supplier_invoice_binding.rs`, `supplier_statement_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Src Documents interface composition
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible documents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. For this module, compare closure over `credit_note_binding.rs`, `debit_note_binding.rs`, `delivery_note_binding.rs`, `dispute_document_binding.rs`, `document_verification_binding.rs`, `expense_receipt_binding.rs`, `goods_receipt_binding.rs`, `payment_voucher_binding.rs`, `purchase_order_binding.rs`, `reimbursement_voucher_binding.rs`, `remittance_advice_binding.rs`, `retention_certificate_binding.rs`, `settlement_confirmation_binding.rs`, `supplier_invoice_binding.rs`, `supplier_statement_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
