<!-- Valuation assumption provenance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the assumption provenance contract for Valuation `provenance`. The planned target `src/provenance/assumption_provenance.rs` appears in the pinned master at source line 1080.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. For assumption provenance, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

# Integration

~~~text
explicit asset identifier and authorized input set
   ↓
Valuation assumption provenance contract
   ↓
valuation request qualification
~~~

# Scalability

No semantic limit is imposed on eligible assumption provenance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two assets have the same assessed amount but different custodians and evidence; substitution is rejected. Verify the assumption provenance result tracks its own scoped evidence; an unavailable owner result stays unresolved.
