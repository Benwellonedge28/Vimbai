<!-- Src Employee Advances interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `advance_approval_binding.rs`, `advance_balance_binding.rs`, `advance_purpose.rs`, `advance_reconciliation.rs`, `advance_reference.rs`, `advance_request.rs`, `advance_settlement_binding.rs`, `excess_expense_entitlement.rs`, `expense_application.rs`, `outstanding_advance.rs`, `unused_advance_return.rs`. The pinned owner design declares `src/employee_advances/mod.rs` at line 941.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Expose declared child interfaces: `advance_approval_binding.rs`, `advance_balance_binding.rs`, `advance_purpose.rs`, `advance_reconciliation.rs`, `advance_reference.rs`, `advance_request.rs`, `advance_settlement_binding.rs`, `excess_expense_entitlement.rs`, `expense_application.rs`, `outstanding_advance.rs`, `unused_advance_return.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `advance_approval_binding.rs`, `advance_balance_binding.rs`, `advance_purpose.rs`, `advance_reconciliation.rs`, `advance_reference.rs`, `advance_request.rs`, `advance_settlement_binding.rs`, `excess_expense_entitlement.rs`, `expense_application.rs`, `outstanding_advance.rs`, `unused_advance_return.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
reviewed claims, reservations and authorized operational evidence
   ↓
Src Employee Advances interface composition
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on eligible employee advances module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. For this module, compare closure over `advance_approval_binding.rs`, `advance_balance_binding.rs`, `advance_purpose.rs`, `advance_reconciliation.rs`, `advance_reference.rs`, `advance_request.rs`, `advance_settlement_binding.rs`, `excess_expense_entitlement.rs`, `expense_application.rs`, `outstanding_advance.rs`, `unused_advance_return.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
