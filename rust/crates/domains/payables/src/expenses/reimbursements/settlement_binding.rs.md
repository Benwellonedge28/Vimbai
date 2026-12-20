<!-- Payables settlement binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement binding contract for Payables `expenses/reimbursements`. The planned target `src/expenses/reimbursements/settlement_binding.rs` appears in the pinned master at source line 887.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. For settlement binding, distinguish proposed, instructed, observed, cleared and independently settled. Records and reads must never submit external payment or execute a trade.

# Integration

~~~text
reviewed claims, reservations and authorized operational evidence
   ↓
Payables settlement binding contract
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on eligible settlement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. Verify the settlement binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
