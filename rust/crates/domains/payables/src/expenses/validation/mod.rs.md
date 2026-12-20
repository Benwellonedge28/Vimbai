<!-- Src Expenses Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `amount_validation.rs`, `budget_binding.rs`, `business_purpose_validation.rs`, `claimant_validation.rs`, `duplicate_claim_detection.rs`, `expense_date_validation.rs`, `expense_policy_validation.rs`, `tax_binding.rs`. The pinned owner design declares `src/expenses/validation/mod.rs` at line 861.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Expose declared child interfaces: `amount_validation.rs`, `budget_binding.rs`, `business_purpose_validation.rs`, `claimant_validation.rs`, `duplicate_claim_detection.rs`, `expense_date_validation.rs`, `expense_policy_validation.rs`, `tax_binding.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `amount_validation.rs`, `budget_binding.rs`, `business_purpose_validation.rs`, `claimant_validation.rs`, `duplicate_claim_detection.rs`, `expense_date_validation.rs`, `expense_policy_validation.rs`, `tax_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed claims, reservations and authorized operational evidence
   ↓
Src Expenses Validation module boundary
   ↓
expense and reimbursement review
~~~

# Scalability

No semantic limit is imposed on eligible expenses / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance. In a synthetic composition fixture, import each previously qualified child (`amount_validation.rs`, `budget_binding.rs`, `business_purpose_validation.rs`, `claimant_validation.rs`, `duplicate_claim_detection.rs`, `expense_date_validation.rs`, `expense_policy_validation.rs`, `tax_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
