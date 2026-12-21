<!-- Src Origination Sources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contract_binding.rs`, `credit_sale_binding.rs`, `invoice_binding.rs`, `loan_obligation_binding.rs`, `manual_receivable.rs`, `membership_assessment_binding.rs`, `service_delivery_binding.rs`, `statutory_assessment_binding.rs`. The pinned owner design declares `src/origination/sources/mod.rs` at line 627.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Expose declared child interfaces: `contract_binding.rs`, `credit_sale_binding.rs`, `invoice_binding.rs`, `loan_obligation_binding.rs`, `manual_receivable.rs`, `membership_assessment_binding.rs`, `service_delivery_binding.rs`, `statutory_assessment_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `contract_binding.rs`, `credit_sale_binding.rs`, `invoice_binding.rs`, `loan_obligation_binding.rs`, `manual_receivable.rs`, `membership_assessment_binding.rs`, `service_delivery_binding.rs`, `statutory_assessment_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Src Origination Sources interface composition
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible origination / sources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it. For this module, compare closure over `contract_binding.rs`, `credit_sale_binding.rs`, `invoice_binding.rs`, `loan_obligation_binding.rs`, `manual_receivable.rs`, `membership_assessment_binding.rs`, `service_delivery_binding.rs`, `statutory_assessment_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
