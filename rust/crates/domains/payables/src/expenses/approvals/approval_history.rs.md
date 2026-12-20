<!-- Expenses / approval history; planned design only, no implementation claimed. -->

# Ownership

This file owns the approval history contract for Payables `expenses/approvals`. The planned target `src/expenses/approvals/approval_history.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 879.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Pin approval history with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
reviewed claims, reservations and authorized operational evidence
   ↓
Expenses / approval history
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on eligible approval history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Pin approval history with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. The latter must retain prior qualified state and cannot grant authority. Change the reviewed payload revision alone; a stale qualification does not issue, apply, settle or post anything.
