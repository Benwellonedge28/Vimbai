<!-- Src Expenses Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_binding.rs`, `approval_history.rs`, `approval_request.rs`, `claim_rejection.rs`, `partial_approval.rs`, `rejection_reason.rs`, `resubmission.rs`. The pinned owner design declares `src/expenses/approvals/mod.rs` at line 872.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Expose declared child interfaces: `approval_binding.rs`, `approval_history.rs`, `approval_request.rs`, `claim_rejection.rs`, `partial_approval.rs`, `rejection_reason.rs`, `resubmission.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `approval_binding.rs`, `approval_history.rs`, `approval_request.rs`, `claim_rejection.rs`, `partial_approval.rs`, `rejection_reason.rs`, `resubmission.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
reviewed claims, reservations and authorized operational evidence
   ↓
Src Expenses Approvals interface composition
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on eligible expenses / approvals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. For this module, compare closure over `approval_binding.rs`, `approval_history.rs`, `approval_request.rs`, `claim_rejection.rs`, `partial_approval.rs`, `rejection_reason.rs`, `resubmission.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
