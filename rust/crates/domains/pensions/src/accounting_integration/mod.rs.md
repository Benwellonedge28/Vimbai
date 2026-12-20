<!-- Src Accounting Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_basis_reference.rs`, `accounting_context.rs`, `accounting_fact.rs`, `accounting_request.rs`, `accounting_result_reference.rs`, `measurement_evidence.rs`, `recognition_evidence.rs`. The pinned owner design declares `src/accounting_integration/mod.rs` at line 1652.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. Expose only mapped local interfaces: `accounting_basis_reference.rs`, `accounting_context.rs`, `accounting_fact.rs`, `accounting_request.rs`, `accounting_result_reference.rs`, `facts/`, `measurement_evidence.rs`, `recognition_evidence.rs`, `reconciliation/`, `reporting/`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `accounting_basis_reference.rs`, `accounting_context.rs`, `accounting_fact.rs`, `accounting_request.rs`, `accounting_result_reference.rs`, `measurement_evidence.rs`, `recognition_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified fund or custody evidence and qualified domain facts
   ↓
Src Accounting Integration interface composition
   ↓
Accounting recognition and Ledger Services receipt intake
~~~

# Scalability

No semantic limit is imposed on eligible accounting integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmountMismatch`, `ReceiptUnverified`, `PostingOutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled. For this module, compare closure over `accounting_basis_reference.rs`, `accounting_context.rs`, `accounting_fact.rs`, `accounting_request.rs`, `accounting_result_reference.rs`, `measurement_evidence.rs`, `recognition_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
