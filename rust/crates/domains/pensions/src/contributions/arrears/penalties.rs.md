# Ownership

This file owns the penalties contract for Pensions `contributions/arrears`. The planned target `src/contributions/arrears/penalties.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 681.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. For penalties, pin the contributions / arrears record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Record the supplied assessed penalty separately from principal contributions and observed remittances.

# Integration

```text
payroll deduction and fund confirmation
   ↓
penalties
   ↓
member allocations and contribution reconciliation
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible penalties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FundReceiptMissing`, `AllocationMismatch`, `DuplicateReceipt`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): USD20 outstanding principal and assessed USD3 penalty remain separate balances; processing the assessment adds no remittance.

Apply [P02](../../../PENSIONS-ACCEPTANCE-164.md#p02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
