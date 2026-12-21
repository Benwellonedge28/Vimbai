<!-- Src Payroll Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility.rs`, `contribution_submission.rs`, `earnings_event.rs`, `employee_reference.rs`, `employer_contribution.rs`, `employment_event.rs`, `payroll_adjustment.rs`, `payroll_period.rs`, `payroll_reversal.rs`, `payroll_schedule.rs`, `pension_deduction.rs`, `reconciliation.rs`, `retirement_event.rs`, `termination_event.rs`. The pinned owner design declares `src/payroll_integration/mod.rs` at line 1448.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. Expose only mapped local interfaces: `compatibility.rs`, `contribution_submission.rs`, `earnings_event.rs`, `employee_reference.rs`, `employer_contribution.rs`, `employment_event.rs`, `payroll_adjustment.rs`, `payroll_period.rs`, `payroll_reversal.rs`, `payroll_schedule.rs`, `pension_deduction.rs`, `reconciliation.rs`, `retirement_event.rs`, `termination_event.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `compatibility.rs`, `contribution_submission.rs`, `earnings_event.rs`, `employee_reference.rs`, `employer_contribution.rs`, `employment_event.rs`, `payroll_adjustment.rs`, `payroll_period.rs`, `payroll_reversal.rs`, `payroll_schedule.rs`, `pension_deduction.rs`, `reconciliation.rs`, `retirement_event.rs`, `termination_event.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
payroll deduction and fund confirmation
   ↓
Src Payroll Integration interface composition
   ↓
member allocations and contribution reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible payroll integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FundReceiptMissing`, `AllocationMismatch`, `DuplicateReceipt`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible. For this module, compare closure over `compatibility.rs`, `contribution_submission.rs`, `earnings_event.rs`, `employee_reference.rs`, `employer_contribution.rs`, `employment_event.rs`, `payroll_adjustment.rs`, `payroll_period.rs`, `payroll_reversal.rs`, `payroll_schedule.rs`, `pension_deduction.rs`, `reconciliation.rs`, `retirement_event.rs`, `termination_event.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
