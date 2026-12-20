<!-- Src Contributions Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `discrepancies.rs`, `employer_schedule.rs`, `member_allocations.rs`, `payroll.rs`, `receipts.rs`, `unmatched.rs`. The pinned owner design declares `src/contributions/reconciliation/mod.rs` at line 686.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. Expose only mapped local interfaces: `discrepancies.rs`, `employer_schedule.rs`, `member_allocations.rs`, `payroll.rs`, `receipts.rs`, `unmatched.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `discrepancies.rs`, `employer_schedule.rs`, `member_allocations.rs`, `payroll.rs`, `receipts.rs`, `unmatched.rs`. Importing the group dispatches no work.

# Integration

~~~text
payroll deduction and fund confirmation
   ↓
Src Contributions Reconciliation module boundary
   ↓
member allocations and contribution reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible contributions / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FundReceiptMissing`, `AllocationMismatch`, `DuplicateReceipt`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible. In a synthetic composition fixture, import each previously qualified child (`discrepancies.rs`, `employer_schedule.rs`, `member_allocations.rs`, `payroll.rs`, `receipts.rs`, `unmatched.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
