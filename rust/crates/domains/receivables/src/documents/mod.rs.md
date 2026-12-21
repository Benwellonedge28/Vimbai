<!-- Src Documents composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `ageing_report_binding.rs`, `balance_confirmation_binding.rs`, `debtor_statement_binding.rs`, `impairment_report_binding.rs`, `invoice_reference_binding.rs`, `open_item_statement_binding.rs`, `recovery_report_binding.rs`. The pinned owner design declares `src/documents/mod.rs` at line 2135.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Expose declared child interfaces: `ageing_report_binding.rs`, `balance_confirmation_binding.rs`, `collection_notice_binding.rs`, `credit_note_binding.rs`, `debit_note_binding.rs`, `debtor_statement_binding.rs`, `document_verification_binding.rs`, `impairment_report_binding.rs`, `invoice_reference_binding.rs`, `open_item_statement_binding.rs`, `payment_plan_binding.rs`, `receipt_document_binding.rs`, `recovery_report_binding.rs`, `write_off_report_binding.rs`. Import is inert and cannot approve or move money. Preserve child authority for `ageing_report_binding.rs`, `balance_confirmation_binding.rs`, `debtor_statement_binding.rs`, `impairment_report_binding.rs`, `invoice_reference_binding.rs`, `open_item_statement_binding.rs`, `recovery_report_binding.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Src Documents composition contract
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible documents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. Independently exercise the boundary with `ageing_report_binding.rs`, `balance_confirmation_binding.rs`, `debtor_statement_binding.rs`, `impairment_report_binding.rs`, `invoice_reference_binding.rs`, `open_item_statement_binding.rs`, `recovery_report_binding.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
