<!-- Assumptions Summary; planned design only, no implementation claimed. -->

# Ownership

This file owns the assumptions summary contract for Pensions `reporting/actuarial`. The planned target `src/reporting/actuarial/assumptions_summary.rs` is declared in its pinned owner design, line 1800.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For assumptions summary, pin the basis, model edition, exact input units, cutoff and observed-versus-assumed status. Revaluation appends a new result, never overwrites a prior qualified snapshot.

# Integration

~~~text
scoped member and scheme records
   ↓
Assumptions Summary
   ↓
authorized statement review and delivery
~~~

# Scalability

No semantic limit is imposed on eligible assumptions summary work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence. In the assumptions summary projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
