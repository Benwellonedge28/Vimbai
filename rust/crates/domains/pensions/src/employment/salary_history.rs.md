<!-- Salary History; planned design only, no implementation claimed. -->

# Ownership

This file owns the salary history contract for Pensions `employment`. The planned target `src/employment/salary_history.rs` is declared in its pinned owner design, line 609.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For salary history, pin the employment record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
scheme authority and validated employment history
   ↓
Salary History
   ↓
member and entitlement records
~~~

# Scalability

No semantic limit is imposed on eligible salary history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration. In the salary history projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
