<!-- Withholding Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the withholding reference contract for Pensions `settlements`. The pinned owner design declares `src/settlements/withholding_reference.rs` at line 1606.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. For withholding reference, pin the settlements record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
verified fund or custody evidence and qualified domain facts
   ↓
Withholding Reference evidence boundary
   ↓
Accounting recognition and Ledger Services receipt intake
~~~

# Scalability

No semantic limit is imposed on eligible withholding reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmountMismatch`, `ReceiptUnverified`, `PostingOutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled. At the withholding reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Match owner proof, not labels or numerical agreement. Compare source result, not an inferred write.
