<!-- Settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement contract for Pensions `accounting_integration/facts`. The pinned owner design declares `src/accounting_integration/facts/settlement.rs` at line 1674.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. For settlement, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

# Integration

~~~text
verified fund or custody evidence and qualified domain facts
   ↓
Settlement
   ↓
Accounting recognition and Ledger Services receipt intake
~~~

# Scalability

No semantic limit is imposed on eligible settlement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmountMismatch`, `ReceiptUnverified`, `PostingOutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled. For the settlement boundary, assert the named invariant without changing owner state; record missing coverage separately.
