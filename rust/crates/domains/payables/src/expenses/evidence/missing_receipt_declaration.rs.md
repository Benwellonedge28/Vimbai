<!-- Payables missing receipt declaration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the missing receipt declaration contract for Payables `expenses/evidence`. The planned target `src/expenses/evidence/missing_receipt_declaration.rs` appears in the pinned master at source line 856.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Missing receipt declaration carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
reviewed claims, reservations and authorized operational evidence
   ↓
Payables missing receipt declaration contract
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on eligible missing receipt declaration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. Verify the missing receipt declaration result tracks its own scoped evidence; an unavailable owner result stays unresolved.
