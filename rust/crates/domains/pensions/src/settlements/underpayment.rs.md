# Ownership

This file owns the underpayment contract for Pensions `settlements`. The planned target `src/settlements/underpayment.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1610.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. For underpayment, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

Compute outstanding difference only on compatible approved and observed amounts without guessing missing receipt values.

# Integration

```text
verified fund or custody evidence and qualified domain facts
   ↓
underpayment
   ↓
Accounting recognition and Ledger Services receipt intake
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible underpayment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmountMismatch`, `ReceiptUnverified`, `PostingOutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approved USD60 and observed USD40 show USD20 outstanding; an unverified receipt for USD20 does not change the difference.

Apply [P06](../../PENSIONS-ACCEPTANCE-164.md#p06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
