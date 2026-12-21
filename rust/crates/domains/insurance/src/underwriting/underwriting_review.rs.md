<!-- Underwriting Review evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the underwriting review contract for Insurance `underwriting`. The pinned owner design declares `src/underwriting/underwriting_review.rs` at line 404.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

A quote or premium assessment is not binding coverage or observed receipt; pin the incident-effective policy edition. For underwriting review, carry reason and decision edition, applying only to the effective scope; correction or appeal creates a linked record and cannot delete prior evidence.

# Integration

~~~text
approved quote and bound policy terms
   ↓
Underwriting Review evidence boundary
   ↓
coverage adjudicator and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible underwriting review work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyNotBound`, `TermsConflict`, `UnknownLimit`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `coverage_window`, `quote_ref`, `limit_kind`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision. At the underwriting review boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For underwriting review, carry reason and decision edition, applying only to the effective scope; correction or appeal creates a linked record and cannot delete prior evidence. Compare source result, not an inferred write.
