<!-- Src Evidence Sources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `bank_confirmation_binding.rs`, `counterparty_confirmation.rs`, `mobile_confirmation_binding.rs`, `payment_receipt_binding.rs`, `provider_report_binding.rs`, `statement_binding.rs`, `terminal_receipt_binding.rs`, `user_declaration.rs`. The pinned owner design declares `src/evidence/sources/mod.rs` at line 1115.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Expose declared child interfaces: `bank_confirmation_binding.rs`, `counterparty_confirmation.rs`, `mobile_confirmation_binding.rs`, `payment_receipt_binding.rs`, `provider_report_binding.rs`, `statement_binding.rs`, `terminal_receipt_binding.rs`, `user_declaration.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `bank_confirmation_binding.rs`, `counterparty_confirmation.rs`, `mobile_confirmation_binding.rs`, `payment_receipt_binding.rs`, `provider_report_binding.rs`, `statement_binding.rs`, `terminal_receipt_binding.rs`, `user_declaration.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
source event receipts and current Accounting approval
   ↓
Src Evidence Sources interface composition
   ↓
qualified fact and ledger reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible evidence / sources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved evidence link references a ledger intent but reply has been lost. Verify the owner using original scoped operation before assigning posted; never resubmit as a new journal. For this module, compare closure over `bank_confirmation_binding.rs`, `counterparty_confirmation.rs`, `mobile_confirmation_binding.rs`, `payment_receipt_binding.rs`, `provider_report_binding.rs`, `statement_binding.rs`, `terminal_receipt_binding.rs`, `user_declaration.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
